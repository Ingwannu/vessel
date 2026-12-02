//! Identity-scoped reads and stream opens cannot follow a replaced saved alias.
use crate::{Act, ActAnswer, ActFailed, Event};
use vessel_app_view::{
    connection::ConnectionContext, machine_book::Name, sessions::SessionAddress,
};

use super::Failure;

#[cfg(not(target_arch = "wasm32"))]
mod admitted;

/// The lookup's weak receipt and the identity against which it was minted.
#[derive(Debug, Clone)]
pub(super) struct Admission {
    pub(super) context: ConnectionContext,
    pub(super) guard: crate::DeliveryGuard,
    pub(super) session: vessel_proto::SessionId,
}

/// An authenticated destination retained after deep-link lookup.
#[derive(Debug, Clone)]
pub struct Binding {
    /// Current validated node-book name, never enough on its own for authority.
    pub host: Name,
    /// The node identity and exact session expected on that connection.
    pub address: SessionAddress,
    original: Option<Admission>,
}
impl Binding {
    /// Bind known metadata to the node's identity, allowing its normal reconnects.
    #[must_use]
    pub const fn for_address(host: Name, address: SessionAddress) -> Self {
        Self::located(host, address, None)
    }

    /// A creation reply was read on this exact selected connection.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn created(
        host: Name,
        context: ConnectionContext,
        session: vessel_proto::SessionId,
        guard: crate::DeliveryGuard,
    ) -> Self {
        let address = SessionAddress {
            node: context.node(),
            session,
        };
        Self::located(
            host,
            address,
            Some(Admission {
                context,
                guard,
                session,
            }),
        )
    }

    /// Whether opening this recorded session requires its original admission.
    #[must_use]
    pub const fn on_original_connection(&self) -> bool {
        self.original.is_some()
    }

    /// Check the current connection before granting a local presentation effect.
    /// A binding issued for a single admission cannot authorize its replacement.
    #[must_use]
    pub fn admits(&self, context: &ConnectionContext, session: vessel_proto::SessionId) -> bool {
        self.host.as_str() == context.machine().as_str()
            && self.address.node == context.node()
            && self.address.session == session
            && self
                .original
                .as_ref()
                .is_none_or(|original| original.context == *context)
            && self.available().is_ok()
    }

    pub(super) const fn located(
        host: Name,
        address: SessionAddress,
        original: Option<Admission>,
    ) -> Self {
        Self {
            host,
            address,
            original,
        }
    }

    pub(super) fn available(&self) -> Result<(), Failure> {
        if let Some(original) = &self.original {
            if original.context.machine().as_str() != self.host.as_str()
                || original.context.node() != self.address.node
                || original.session != self.address.session
            {
                return Err(Failure::AdmissionUnavailable);
            }
            original
                .guard
                .validate(&original.context)
                .map_err(|_retired| Failure::AdmissionUnavailable)?;
        }
        Ok(())
    }

    /// Check the exact bound node and any original lease before dispatch.
    #[must_use]
    pub fn allows_connection(&self, connection: &ConnectionContext) -> bool {
        connection.machine().as_str() == self.host.as_str()
            && connection.node() == self.address.node
            && self
                .original
                .as_ref()
                .is_none_or(|original| &original.context == connection && self.available().is_ok())
    }
}
/// Only passive session reads are accepted on the navigation hydration path.
#[derive(Debug, Clone, Copy)]
pub enum Read {
    /// The session's current metadata.
    Info,
    /// The session's current conversation projection.
    Conversation,
}
impl Read {
    fn act(self) -> Act {
        match self {
            Self::Info => Act::Info,
            Self::Conversation => Act::Conversation,
        }
    }
}
/// A passive operation bound to the node authenticated during navigation.
#[derive(Debug)]
pub enum Access {
    /// Hydrate metadata or pending conversation state.
    Read {
        /// Authenticated target retained by the opened session.
        binding: Binding,
        /// Which passive projection is needed.
        read: Read,
    },
    /// Follow the existing log without starting a provider.
    Follow(Binding),
}
impl Access {
    #[cfg(not(target_arch = "wasm32"))]
    fn binding(&self) -> &Binding {
        match self {
            Self::Read { binding, .. } | Self::Follow(binding) => binding,
        }
    }
    /// Queue/transport refusal still settles the exact screen read or stream.
    #[must_use]
    pub fn refused(self, failure: ActFailed) -> Event {
        match self {
            Self::Read { binding, read } => Event::Acted(ActAnswer {
                terminal: None,
                machine: binding.host.as_str().to_owned(),
                session: binding.address.session,
                kind: read.act().kind(),
                result: Err(failure),
            }),
            Self::Follow(binding) => Event::SessionLost {
                session: binding.address.session,
                why: failure.message,
            },
        }
    }
}
#[cfg(not(target_arch = "wasm32"))]
impl crate::State {
    pub(crate) fn session_access(&mut self, access: Access) {
        let binding = access.binding();
        if let Some(original) = &binding.original {
            let session = binding.address.session;
            let selected = binding.available().and_then(|()| {
                self.selected_connection(&original.context)
                    .map_err(|_retired| Failure::AdmissionUnavailable)
            });
            match selected {
                Ok(selected) => self.session_access_admitted(access, selected),
                Err(_offline) => self.session_access_failed(access, unavailable(session)),
            }
            return;
        }
        let failure = match self.clients.get(binding.host.as_str()) {
            Some(connected) if connected.client.node().id == binding.address.node => None,
            Some(_) => Some(ActFailed {
                code: Some(vessel_proto::ErrorCode::Conflict),
                message: "The authenticated session destination changed".to_owned(),
            }),
            None => Some(ActFailed {
                code: None,
                message: crate::LinkError::NotConnected(binding.host.as_str().to_owned())
                    .to_string(),
            }),
        };
        if let Some(failure) = failure {
            self.session_access_failed(access, failure);
            return;
        }
        // Both lookup and capture happen synchronously in the link actor. No
        // refresh can replace the validated client between these two operations.
        match access {
            Access::Read { binding, read } => {
                self.act(binding.host.as_str(), binding.address.session, read.act());
            }
            Access::Follow(binding) => self.open(binding.host.as_str(), binding.address.session),
        }
    }

    fn session_access_failed(&self, access: Access, failure: ActFailed) {
        let events = self.events.clone();
        drop(tokio::spawn(async move {
            let _closed = events.send(access.refused(failure)).await;
        }));
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn unavailable(session: vessel_proto::SessionId) -> ActFailed {
    ActFailed {
        code: None,
        message: format!("Session {session} is unavailable on its original connection"),
    }
}
