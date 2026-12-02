//! Read Codex's persisted messages independently of any session launch plan.

use std::path::Path;
use std::time::Duration;

use vessel_harness::{SavedMessage, codex_history_command};
use vessel_proto::HarnessSessionId;

use super::SessionRuntime;

impl SessionRuntime {
    /// Read one authorized Codex conversation from its prevalidated account.
    /// The probe does not register an agent and has no launch credentials.
    pub async fn read_codex_history(
        &self,
        root: &Path,
        scratch: &Path,
        cwd: &Path,
        session: &HarnessSessionId,
    ) -> Option<Vec<SavedMessage>> {
        self.launch_admission().check().ok()?;
        let lookup = self.config.harness_lookup.clone();
        let env = self.config.harness_env.clone();
        let account = root.to_owned();
        let scratch = scratch.to_owned();
        let command = tokio::task::spawn_blocking(move || {
            codex_history_command(&lookup, &env, &account, &scratch)
        })
        .await
        .ok()??;
        self.launch_admission().check().ok()?;
        let limit = self
            .config
            .agent_handshake_timeout
            .min(Duration::from_secs(8));
        tokio::select! {
            () = self.shutdown.cancelled() => None,
            messages = vessel_agent::codex_saved_messages(&command, root, cwd, session, limit) => messages,
        }
    }
}
