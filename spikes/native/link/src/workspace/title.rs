//! Rename a canonical registry workspace from its original authenticated admission.

use vessel_app_view::{connection::ConnectionContext, layout::RenameTicket};
use vessel_proto::{SessionId, SessionTitle, WorkspaceId};

/// The workspace the registry says contains the visible session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// Immutable node and admission generation.
    pub connection: ConnectionContext,
    /// The session whose membership must still agree before writing.
    pub session: SessionId,
    /// The exact registry identity captured by the menu.
    pub workspace: WorkspaceId,
}

/// One form submission, including an explicit reset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    /// Distinguishes submissions across forms and navigation.
    pub ticket: RenameTicket,
    /// The original workspace.
    pub target: Target,
    /// The override to save, or None to use the default.
    pub title: Option<SessionTitle>,
}

/// The node's acknowledgement, valid only while its admission can deliver.
#[derive(Debug)]
pub struct Answer {
    /// The exact operation that settled.
    pub request: Request,
    guard: Option<crate::DeliveryGuard>,
}

impl Request {
    /// A refusal carries the same correlation and no confirmation.
    #[must_use]
    pub const fn refused(self) -> Answer {
        Answer {
            request: self,
            guard: None,
        }
    }
}

impl Answer {
    /// The workspace and title matched the request under a still-live lease.
    #[must_use]
    pub fn confirmed(&self) -> bool {
        self.guard
            .as_ref()
            .is_some_and(|guard| guard.validate(&self.request.target.connection).is_ok())
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod run;
