//! Registry navigation keeps the selected physical connection across all calls.

use std::path::PathBuf;

use vessel_app_view::{
    connection::ConnectionContext,
    workspace::{file_ticket::FileTicket, problem::Problem},
};
use vessel_proto::WorkspaceId;
use vessel_proto::registry::{RegistryRevision, RegistrySnapshot};

/// Operation on the selected node's workspace registry.
#[derive(Debug)]
pub enum Operation {
    /// Read the full registry, including archived entries and members.
    Inspect,
    /// Open the exact workspace at a directory the person selected.
    Open(PathBuf),
    /// Restore the exact archived revision the person inspected.
    Restore {
        /// Archived workspace identity.
        workspace: WorkspaceId,
        /// The inspected revision.
        expected: RegistryRevision,
    },
}

/// Request captured from the window before dispatch.
#[derive(Debug)]
pub struct Ask {
    /// Concrete original connection.
    pub context: ConnectionContext,
    /// Correlation owned by the window.
    pub ticket: FileTicket,
    /// The requested action.
    pub operation: Operation,
}

/// A read snapshot and an optional newly opened identity.
#[derive(Debug)]
pub struct Opened {
    /// Registry received from the original connection.
    pub registry: RegistrySnapshot,
    /// When a directory was opened, select the returned identity.
    pub selected: Option<WorkspaceId>,
}

/// Correlated workspace navigation result.
#[derive(Debug)]
pub struct Answer {
    /// The caller's original selection.
    pub context: ConnectionContext,
    /// The caller's exact request.
    pub ticket: FileTicket,
    /// Snapshot obtained after the acknowledged operation.
    pub result: Result<Box<Opened>, Problem>,
}

impl Ask {
    pub(super) fn refused(self, problem: Problem) -> Answer {
        Answer {
            context: self.context,
            ticket: self.ticket,
            result: Err(problem),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use super::{Answer, Ask, Opened, Operation};
    use crate::connections::{RequestFailure, SelectedConnection};
    use crate::workspace::calls::problem;
    use vessel_app_view::workspace::problem::Problem;
    use vessel_proto::registry::{GetRegistry, OpenProjectWorkspace, RestoreWorkspace};

    pub(in crate::workspace) async fn run(selected: SelectedConnection, ask: Ask) -> Answer {
        let result = operate(&selected, ask.context.node(), ask.operation).await;
        Answer {
            context: ask.context,
            ticket: ask.ticket,
            result,
        }
    }

    async fn operate(
        selected: &SelectedConnection,
        node: vessel_proto::NodeId,
        operation: Operation,
    ) -> Result<Box<Opened>, Problem> {
        let workspace = match operation {
            Operation::Inspect => None,
            Operation::Open(path) => {
                let opened = selected
                    .call(OpenProjectWorkspace { node, path })
                    .await
                    .map_err(refused)?;
                Some(opened.id)
            }
            Operation::Restore {
                workspace,
                expected,
            } => {
                let _restored = selected
                    .call(RestoreWorkspace {
                        node,
                        workspace,
                        expected,
                    })
                    .await
                    .map_err(refused)?;
                None
            }
        };
        let registry = selected
            .call(GetRegistry::default())
            .await
            .map_err(refused)?;
        if registry.node != node {
            return Err(Problem::Unsent);
        }
        if workspace.is_some_and(|id| !registry.workspaces.iter().any(|entry| entry.id == id)) {
            return Err(Problem::Unsent);
        }
        Ok(Box::new(Opened {
            registry,
            selected: workspace,
        }))
    }

    fn refused(error: RequestFailure) -> Problem {
        match error {
            RequestFailure::Call(error) => problem(&error),
            RequestFailure::Refused(_) => Problem::Gone(String::new()),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) use native::run;
