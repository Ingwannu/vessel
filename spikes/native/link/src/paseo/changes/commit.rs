//! The Paseo checkout commit request. The daemon owns staging and invokes
//! the repository's normal commit path under its workspace.write permission.

use serde_json::json;
use vessel_proto::workspace::CommitMessage;

use super::{ChangesClient, ChangesError};

/// Which changes the daemon may include in the commit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommitScope {
    /// Commit the existing index and leave unstaged files alone.
    Staged,
    /// Stage every eligible change and then commit the resulting index.
    All,
}

impl ChangesClient {
    /// Commit a user-supplied message against the bound workspace checkout.
    ///
    /// # Errors
    /// The daemon can refuse, Git can fail, or the acknowledgement can be lost.
    /// For an all-changes commit, a Git failure can leave the index staged.
    pub async fn commit(
        &self,
        message: &CommitMessage,
        scope: CommitScope,
    ) -> Result<(), ChangesError> {
        self.operation(
            json!({
                "type": "checkout_commit_request",
                "cwd": self.cwd.0.as_ref(),
                "message": message.as_str(),
                "addAll": scope == CommitScope::All,
            }),
            "checkout_commit_response",
        )
        .await
    }
}
