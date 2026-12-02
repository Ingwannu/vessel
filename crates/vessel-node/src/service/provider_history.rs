//! Passive chat reopen uses only the authenticated session on this node.

use vessel_proto::SessionId;

use super::{Connection, NodeService};

impl NodeService {
    pub(super) async fn restore_saved_history(&self, connection: &Connection, id: SessionId) {
        if connection.principal().agent().is_some() || self.lifecycle.is_draining() {
            return;
        }
        if let Err(error) = self
            .sessions
            .restore_saved_history(id, &self.profiles, self.probes.dir())
            .await
        {
            // Reading the Vessel journal stays available even if the
            // supplement cannot be committed. Provider text is kept private.
            tracing::debug!(session = %id, ?error, "saved provider history was unavailable");
        }
    }
}
