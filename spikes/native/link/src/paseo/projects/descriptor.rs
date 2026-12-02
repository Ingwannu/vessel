//! Identity and descriptor fields consumed by navigation. Host paths are opaque
//! strings because the daemon and desktop may run on different platforms.

use serde::{Deserialize, Serialize};

macro_rules! directory_text {
    ($name:ident, $doc:literal) => {
        #[doc = $doc]
        #[derive(Clone, Debug, Deserialize, PartialEq, Eq, Hash, Serialize)]
        #[serde(try_from = "String")]
        pub struct $name(String);

        impl $name {
            /// Render or forward the daemon's exact value.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl TryFrom<String> for $name {
            type Error = &'static str;

            fn try_from(value: String) -> Result<Self, Self::Error> {
                if value.trim().is_empty() || value.contains('\0') {
                    return Err(concat!("invalid ", stringify!($name)));
                }
                Ok(Self(value))
            }
        }
    };
}

directory_text!(HostId, "Authenticated Paseo server identity.");
directory_text!(ProjectId, "Project identity on the selected daemon.");
directory_text!(WorkspaceId, "Workspace identity on the selected daemon.");
directory_text!(
    DirectoryPath,
    "Host-native path, kept unchanged across the transport."
);

/// Project registry row with the associated root on its own daemon.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    /// Identity accepted by the workspace-directory filter.
    #[serde(rename = "projectId")]
    pub id: ProjectId,
    /// Current display name, including a daemon-side override.
    #[serde(rename = "projectDisplayName")]
    pub name: String,
    /// Project root as determined by the server.
    #[serde(rename = "projectRootPath")]
    pub root: DirectoryPath,
}

/// Workspace registry row. A workspace exists independently of its agents.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Workspace {
    /// Stable identity used by workspace-scoped daemon operations.
    pub id: WorkspaceId,
    /// Project placement resolved by the daemon.
    pub project: Project,
    /// Current workspace name.
    pub name: String,
    /// The workspace's own checkout or directory, used for terminal/files/etc.
    pub directory: DirectoryPath,
}

/// A daemon-managed destination status from its host directory.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum HostStatus {
    /// The manager is connecting to the destination.
    Connecting,
    /// The manager reports an available route.
    Online,
    /// The destination is offline.
    Offline,
    /// Establishing a route failed.
    Error,
    /// The registration is disabled.
    Disabled,
    /// A newer daemon reported a state this desktop cannot use.
    #[serde(other)]
    Unknown,
}

/// Registered destination, without any credential or connection link.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostSummary {
    /// May be absent until the destination has authenticated to the manager.
    pub server_id: Option<HostId>,
    /// User-assigned destination label.
    pub label: Option<String>,
    /// Advertised route availability.
    pub status: HostStatus,
    #[serde(default)]
    metadata: HostMetadata,
}

impl HostSummary {
    /// A registration can be selected only after the manager admitted it and
    /// its authenticated ID agrees with any native relay invitation on file.
    #[must_use]
    pub fn verified_server_id(&self) -> Option<&HostId> {
        let server = self.server_id.as_ref()?;
        (self.status == HostStatus::Online && !self.identity_mismatch()).then_some(server)
    }

    /// An authenticated ID disagrees with the ID reviewed at enrollment.
    #[must_use]
    pub fn identity_mismatch(&self) -> bool {
        self.server_id.as_ref().is_some_and(|actual| {
            self.metadata
                .expected_server_id
                .as_deref()
                .is_some_and(|expected| expected != actual.as_str())
        })
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
struct HostMetadata {
    #[serde(rename = "vessel.gpui.expected_server_id")]
    expected_server_id: Option<String>,
}

/// One authenticated managing daemon's directory of known hosts.
#[derive(Clone, Debug, Deserialize)]
pub struct HostDirectory {
    #[serde(rename = "self")]
    manager: HostIdentity,
    /// Destinations registered on the manager.
    pub hosts: Vec<HostSummary>,
}

impl HostDirectory {
    /// Identity of the daemon that returned the directory.
    #[must_use]
    pub fn server_id(&self) -> &HostId {
        &self.manager.server_id
    }

    /// Name of the daemon that returned the directory.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.manager.label
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct HostIdentity {
    server_id: HostId,
    label: String,
}
