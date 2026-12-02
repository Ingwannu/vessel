//! Independent project/workspace registry contracts (ADR 0082).
//! No IO or inferred cwd identity. The six metadata calls are protocol 25;
//! `project.create_directory` is protocol 34 (ADR 0113); the
//! retained restore has its own pending protocol. Other values without a
//! method row remain unavailable.
//! `workspace.list` and `workspace.get` also carry a served diff stat
//! (ADR 0120) once that protocol is assigned; until then the fields are absent.

mod automation;
mod config;
mod diff_stat;
mod project;
mod snapshot;
mod workspace;

pub use automation::{BlockedSource, ReleaseWorkspaceAutomation, WorkspaceAutomation};
pub use config::{
    ConfigDocument, ConfigRevision, ConfigText, ConfigTextError, ConfigValidity, MAX_CONFIG_BYTES,
    ReadProjectConfig, WriteProjectConfig,
};
pub use diff_stat::{DIFF_STAT_PROTOCOL, DiffStat, ServedWorkspace, serves_diff_stat};
pub use project::{
    CreateProjectDirectory, DirectoryName, DirectoryNameError, ProjectMetadata,
    ReadProjectMetadata, RenameProject,
};
pub use workspace::{
    ArchiveWorkspace, ArchiveWorkspaces, CreateWorkspace, CreateWorkspaceSession, DiffStatRevision,
    GetWorkspace, ListWorkspaces, OpenProjectWorkspace, PinWorkspace, RegistryRevision,
    RenameWorkspace, RestoreWorkspace, WorkspaceBacking, WorkspaceDescriptor, WorkspaceIsolation,
    WorkspaceLifecycle, WorkspaceList, WorkspacePin, WorkspaceVisibility,
    WorkspaceVisibilityFilter,
};

pub use snapshot::{GetRegistry, RegistrySnapshot, WorkspaceMembership, WorkspaceResource};

use crate::ProtocolVersion;

/// Protocol 25 (2026-11-15): the six metadata methods only, `workspace.registry`,
/// `.list`, `.get`, `.rename`, `.pin` and `.release_automation` (Read for the
/// first three, Operate for the rest, all unary and fleet-forwardable). Their
/// effects are complete: reads, a title or pin compare-and-set, and clearing
/// the retained blocked-source gate. The earlier threshold, every lifecycle,
/// receipt and UI/CLI effect validated before any call ships, is superseded
/// for these six alone. Filesystem provisioning, generation, resource start
/// and exit, archive, restore and deletion, config IO, editor launch and D2
/// effects are outside protocol 25.
/// Assigned in merge order at the node line; it was None while reviewed.
pub const PROJECT_WORKSPACE_REGISTRY: Option<ProtocolVersion> = Some(ProtocolVersion::new(25));

/// `workspace.open_project` opens a person's directory by exact workspace identity.
/// Activation follows the producer and both user entry points.
pub const OPEN_PROJECT_WORKSPACE_PROTOCOL: Option<ProtocolVersion> = Some(ProtocolVersion::new(54));

/// Exact registry-backed chat creation. Activated in protocol order by the merge owner.
pub const WORKSPACE_SESSION_PROTOCOL: Option<ProtocolVersion> = Some(ProtocolVersion::new(55));

/// `workspace.restore` reactivates an exact archived managed checkout in place.
pub const WORKSPACE_RESTORE_PROTOCOL: Option<ProtocolVersion> = Some(ProtocolVersion::new(51));

/// `project.create_directory` (ADR 0113): one new empty folder made a
/// project, as Paseo's New directory; from the same protocol the node
/// expands a leading `~` in that call's parent, `project.add`'s path and
/// `project.clone`'s parent. Assigned 34 at its node-line merge, the next
/// free number after ADR 0111's 33.
pub const PROJECT_DIRECTORY_PROTOCOL: Option<ProtocolVersion> = Some(ProtocolVersion::new(34));

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Method, Request as _, WorkspaceId};

    #[test]
    fn exact_directory_registration_requires_the_open_project_protocol() {
        let mut request = crate::workspace::AddProject {
            path: "/fixture/child".into(),
            name: None,
            exact_node: None,
        };
        let ordinary = request.clone().into_call();
        assert_eq!(ordinary.required_protocol(), Method::AddProject.since());
        request.exact_node = Some(crate::NodeId::random());
        assert_eq!(
            request.into_call().required_protocol(),
            OPEN_PROJECT_WORKSPACE_PROTOCOL
        );
    }

    #[test]
    fn workspace_restore_keeps_its_assigned_protocol() {
        assert_eq!(WORKSPACE_RESTORE_PROTOCOL, Some(ProtocolVersion::new(51)));
    }
    #[test]
    fn registry_methods_share_one_feature_gate_and_preserve_typed_response_targets() {
        let requests = [
            ReleaseWorkspaceAutomation {
                workspace: WorkspaceId::random(),
                expected: RegistryRevision::ZERO,
                source: BlockedSource::ChangeRequest {
                    number: crate::forge::PullNumber::new(1).unwrap(),
                    head_repository: crate::forge::RepoRef {
                        kind: crate::forge::ForgeKind::Github,
                        host: "github.com".parse().unwrap(),
                        path: "fork/project".parse().unwrap(),
                    },
                },
            }
            .into_call(),
            GetRegistry::default().into_call(),
            ListWorkspaces::default().into_call(),
            GetWorkspace {
                workspace: WorkspaceId::random(),
                changed_from: None,
            }
            .into_call(),
            RenameWorkspace {
                workspace: WorkspaceId::random(),
                title: None,
            }
            .into_call(),
            PinWorkspace {
                workspace: WorkspaceId::random(),
                pin: WorkspacePin::Unpinned,
            }
            .into_call(),
        ];
        for call in requests {
            assert_eq!(call.required_protocol(), PROJECT_WORKSPACE_REGISTRY);
            assert_eq!(call.method().since(), PROJECT_WORKSPACE_REGISTRY);
            assert_eq!(call.method().shape(), crate::MethodShape::Unary);
        }
        assert_eq!(GetWorkspace::METHOD, Method::GetWorkspace);
    }
}
