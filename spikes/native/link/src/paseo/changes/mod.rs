//! Selected-workspace Git operations on Paseo. JSON ends here, before GPUI
//! receives checkout facts and the existing native Changes presentation data.

mod commit;
mod diff;

use std::sync::Arc;

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use thiserror::Error;

use super::transport::{PaseoClient, PaseoError, PaseoGeneration};
use diff::DiffReply;

pub use commit::CommitScope;
pub use diff::{ChangedFile, DiffSnapshot, FileBody};

/// The directory of a selected workspace on its daemon, in that host's syntax.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct WorkspaceCwd(Arc<str>);

impl WorkspaceCwd {
    /// Preserve the daemon's directory verbatim across local OS boundaries.
    #[must_use]
    pub fn new(path: &str) -> Option<Self> {
        (!path.is_empty() && !path.contains('\0')).then(|| Self(Arc::from(path)))
    }

    fn check(&self, path: &str) -> Result<(), ChangesError> {
        if path == self.0.as_ref() {
            Ok(())
        } else {
            Err(ChangesError::WrongCheckout)
        }
    }
}

/// A branch reported by the selected daemon.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Branch(String);

impl Branch {
    /// The daemon's display and switch name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Checkout facts used to make the comparison and branch controls available.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitStatus {
    current_branch: Option<Branch>,
    comparison_base_ref: Option<String>,
    is_dirty: Option<bool>,
}

impl GitStatus {
    /// Whether the daemon reports pending index or working-tree changes.
    #[must_use]
    pub const fn has_changes(&self) -> bool {
        matches!(self.is_dirty, Some(true))
    }

    /// Checkout branch, or no name for a detached HEAD.
    #[must_use]
    pub fn branch(&self) -> Option<&Branch> {
        self.current_branch
            .as_ref()
            .filter(|branch| branch.as_str() != "HEAD" && !branch.as_str().is_empty())
    }

    fn base(&self) -> Option<&str> {
        self.comparison_base_ref
            .as_deref()
            .filter(|base| !base.is_empty())
    }
}

/// Paseo offers the comparisons on the same workspace target and diff engine.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Comparison {
    /// Index and worktree changes against HEAD.
    #[default]
    Uncommitted,
    /// Committed changes against the merge base.
    Base,
    /// Committed and pending changes against the merge base.
    All,
}

/// Latest checkout identity with its comparison result kept separate so a
/// large or failed diff can still leave the branch chooser available.
#[derive(Debug)]
pub enum Checkout {
    /// The selection is a plain directory.
    Directory,
    /// Git status was retrieved successfully.
    Git {
        /// Current branch and base facts.
        status: GitStatus,
        /// The requested comparison.
        diff: Result<DiffSnapshot, ChangesError>,
    },
}

/// A typed failure at the checkout API boundary.
#[derive(Debug, Error)]
pub enum ChangesError {
    /// The selected authenticated socket refused or lost the request.
    #[error(transparent)]
    Transport(#[from] PaseoError),
    /// The daemon's response did not follow the checkout schema.
    #[error("Invalid checkout response")]
    Protocol(#[from] serde_json::Error),
    /// The daemon named a different directory.
    #[error("The daemon answered for a different checkout")]
    WrongCheckout,
    /// The checkout request failed in the daemon.
    #[error("{0}")]
    Daemon(String),
    /// A base comparison requires the checkout's actual comparison base.
    #[error("Comparison base is unavailable. Select Uncommitted to view pending changes.")]
    MissingBase,
    /// The mutation came back unsuccessful without an explanatory error.
    #[error("The daemon did not complete the checkout operation")]
    Unsuccessful,
    /// The JSON snapshot exceeded the Paseo daemon's structured-diff limit.
    #[error("Diff too large to display")]
    DiffTooLarge,
}

#[derive(Debug, Deserialize)]
struct Envelope<T> {
    payload: T,
}

#[derive(Debug, Deserialize)]
struct CheckoutError {
    message: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StatusReply {
    cwd: String,
    is_git: bool,
    error: Option<CheckoutError>,
    #[serde(flatten)]
    status: GitStatus,
}

#[derive(Debug, Deserialize)]
struct BranchReply {
    branches: Vec<Branch>,
    error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OperationReply {
    cwd: String,
    success: bool,
    error: Option<CheckoutError>,
}

/// These operations share one selected cwd and authenticated generation, even
/// across a status-then-diff read. Transport reconnects never retarget a write.
#[derive(Clone)]
pub struct ChangesClient {
    client: PaseoClient,
    generation: PaseoGeneration,
    cwd: WorkspaceCwd,
}

impl std::fmt::Debug for ChangesClient {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        fmt.debug_struct("ChangesClient")
            .field("generation", &self.generation)
            .finish_non_exhaustive()
    }
}

impl ChangesClient {
    /// Bind the selected host generation and workspace.
    #[must_use]
    pub fn new(client: PaseoClient, generation: PaseoGeneration, cwd: WorkspaceCwd) -> Self {
        Self {
            client,
            generation,
            cwd,
        }
    }

    async fn request<T: DeserializeOwned>(
        &self,
        message: Value,
        response_type: &str,
    ) -> Result<T, ChangesError> {
        let response = self
            .client
            .request_on(self.generation, message, response_type)
            .await?;
        let envelope = serde_json::from_value::<Envelope<T>>(response)?;
        Ok(envelope.payload)
    }

    /// Read status followed by a finite checkout diff snapshot.
    ///
    /// # Errors
    /// The checkout's status could not be read or authenticated.
    pub async fn checkout(&self, mode: Comparison) -> Result<Checkout, ChangesError> {
        let reply: StatusReply = self
            .request(
                json!({ "type": "checkout_status_request", "cwd": self.cwd.0.as_ref() }),
                "checkout_status_response",
            )
            .await?;
        self.cwd.check(&reply.cwd)?;
        if let Some(error) = reply.error {
            return Err(ChangesError::Daemon(error.message));
        }
        if !reply.is_git {
            return Ok(Checkout::Directory);
        }
        let status = reply.status;
        let diff = self.diff(&status, mode).await;
        Ok(Checkout::Git { status, diff })
    }

    async fn diff(
        &self,
        status: &GitStatus,
        mode: Comparison,
    ) -> Result<DiffSnapshot, ChangesError> {
        let compare = match mode {
            Comparison::Uncommitted => json!({ "mode": mode }),
            Comparison::Base | Comparison::All => {
                let base = status.base().ok_or(ChangesError::MissingBase)?;
                json!({ "mode": mode, "baseRef": base })
            }
        };
        let reply: DiffReply = self
            .request(
                json!({
                    "type": "checkout.diff.get.request",
                    "cwd": self.cwd.0.as_ref(),
                    "compare": compare,
                }),
                "checkout.diff.get.response",
            )
            .await?;
        self.cwd.check(&reply.cwd)?;
        reply.snapshot()
    }

    /// Read branch suggestions for the picker search, up to Paseo's limit.
    ///
    /// # Errors
    /// The daemon refused or could not list branches.
    pub async fn branches(&self, query: &str) -> Result<Vec<Branch>, ChangesError> {
        let reply: BranchReply = self
            .request(
                json!({
                    "type": "branch_suggestions_request",
                    "cwd": self.cwd.0.as_ref(),
                    "query": query,
                    "limit": 200,
                }),
                "branch_suggestions_response",
            )
            .await?;
        reply
            .error
            .map_or(Ok(reply.branches), |error| Err(ChangesError::Daemon(error)))
    }

    /// Switch to the selected branch using Paseo's normal Git worktree checks.
    ///
    /// # Errors
    /// The daemon refused the switch, reported a conflict, or disconnected.
    pub async fn switch(&self, branch: &Branch) -> Result<(), ChangesError> {
        self.operation(
            json!({
                "type": "checkout_switch_branch_request",
                "cwd": self.cwd.0.as_ref(),
                "branch": branch,
            }),
            "checkout_switch_branch_response",
        )
        .await
    }

    /// Invalidate the daemon's cached checkout status and diff before rereading.
    ///
    /// # Errors
    /// The daemon could not refresh its checkout facts.
    pub async fn refresh(&self) -> Result<(), ChangesError> {
        self.operation(
            json!({ "type": "checkout.refresh.request", "cwd": self.cwd.0.as_ref() }),
            "checkout.refresh.response",
        )
        .await
    }

    async fn operation(&self, message: Value, response_type: &str) -> Result<(), ChangesError> {
        let reply: OperationReply = self.request(message, response_type).await?;
        self.cwd.check(&reply.cwd)?;
        if let Some(error) = reply.error {
            return Err(ChangesError::Daemon(error.message));
        }
        if !reply.success {
            return Err(ChangesError::Unsuccessful);
        }
        Ok(())
    }
}
