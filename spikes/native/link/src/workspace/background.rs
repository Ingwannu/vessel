//! A Background work request captures the chat and the selected connection.

use vessel_app_view::{connection::ConnectionContext, workspace::problem::Problem};
use vessel_proto::{ChangeWatchId, SessionId, forge::BackgroundWork};

/// One request while a chat's Background work panel is open.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct RequestId(u64);

impl RequestId {
    /// The next request in this window, or none if its sequence is exhausted.
    #[must_use]
    pub fn next(self) -> Option<Self> {
        self.0.checked_add(1).map(Self)
    }
}

/// A read or a person-selected stop from the chat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ask {
    /// Exact admitted node connection.
    pub context: ConnectionContext,
    /// The displayed chat.
    pub session: SessionId,
    /// The panel's request identity.
    pub id: RequestId,
    /// Stop this exact generation before re-reading, when requested.
    pub stop: Option<ChangeWatchId>,
}

/// The list following the requested operation, or its refusal.
#[derive(Debug)]
pub struct Answer {
    /// The original chat and connection.
    pub ask: Ask,
    /// The complete list after a successful read or stop.
    pub result: Result<BackgroundWork, Problem>,
}

impl Ask {
    pub(super) fn refused(self, problem: &Problem) -> Answer {
        Answer {
            ask: self,
            result: Err(problem.clone()),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use std::time::Duration;
    use vessel_client::Unary;
    use vessel_proto::forge::{ListBackgroundWork, StopBackgroundWork};

    use super::{Answer, Ask, Problem};
    use crate::connections::{RequestFailure, SelectedConnection};

    pub(super) async fn run(selected: SelectedConnection, ask: Ask) -> Answer {
        let result = read(&selected, &ask).await;
        Answer { ask, result }
    }

    async fn read(
        selected: &SelectedConnection,
        ask: &Ask,
    ) -> Result<vessel_proto::forge::BackgroundWork, Problem> {
        if let Some(watch) = ask.stop {
            let _stopped = call(
                selected,
                StopBackgroundWork {
                    session: ask.session,
                    watch,
                },
            )
            .await?;
        }
        call(
            selected,
            ListBackgroundWork {
                session: ask.session,
                known: None,
            },
        )
        .await
    }

    async fn call<R: Unary>(
        selected: &SelectedConnection,
        request: R,
    ) -> Result<R::Response, Problem> {
        tokio::time::timeout(Duration::from_secs(15), selected.call(request))
            .await
            .map_err(|elapsed| Problem::Gone(elapsed.to_string()))?
            .map_err(|error| match error {
                RequestFailure::Call(error) => super::super::calls::problem(&error),
                RequestFailure::Refused(_) => Problem::Gone(String::new()),
            })
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) async fn run(selected: crate::connections::SelectedConnection, ask: Ask) -> Answer {
    native::run(selected, ask).await
}
