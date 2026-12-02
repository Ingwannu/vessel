//! Per-installation enable/disable actions. A socket interruption makes the
//! result uncertain because the daemon may already have saved the change.

use gpui::{Context, Task};
use vessel_app_link::paseo::{
    plugins::{self, Enablement, PluginError, PluginId},
    transport::PaseoError,
};

use super::{Connection, Plugins, Read};

#[derive(Clone, Copy)]
pub(super) enum Failure {
    Refused,
    Unconfirmed,
}

pub(super) struct Lifecycle {
    pending: Option<Task<()>>,
    pub(super) failure: Option<Failure>,
}

impl Lifecycle {
    pub(super) fn new() -> Self {
        Self {
            pending: None,
            failure: None,
        }
    }

    pub(super) fn busy(&self) -> bool {
        self.pending.is_some()
    }

    pub(super) fn disconnected(&mut self) {
        if self.pending.take().is_some() {
            self.failure = Some(Failure::Unconfirmed);
        }
    }
}

impl Plugins {
    pub(super) fn set_enablement(
        &mut self,
        plugin: PluginId,
        current: Enablement,
        cx: &mut Context<'_, Self>,
    ) {
        let (Connection::Online(generation), Read::Ready(inventory)) =
            (self.connection, &self.inventory)
        else {
            return;
        };
        if self.lifecycle.busy()
            || !inventory
                .plugins
                .iter()
                .any(|row| row.id == plugin && row.enablement == Some(current))
        {
            return;
        }
        let desired = current.toggled();
        let client = self.page.client.clone();
        let request_client = client.clone();
        let request = self.page.runtime.spawn(async move {
            plugins::set_enablement(&request_client, generation, &plugin, desired).await
        });
        self.lifecycle.failure = None;
        self.lifecycle.pending = Some(cx.spawn(async move |this, cx| {
            let result = request.await;
            let _closed = this.update(cx, |page, cx| {
                if page.accepts(&client, generation) {
                    page.lifecycle.pending = None;
                    page.lifecycle.failure = match result {
                        Ok(Ok(confirmed)) if confirmed == desired => None,
                        Ok(Err(PluginError::Transport(
                            PaseoError::Refused | PaseoError::PermissionDenied,
                        ))) => Some(Failure::Refused),
                        Ok(Ok(_) | Err(_)) | Err(_) => Some(Failure::Unconfirmed),
                    };
                    // Even a refused or ambiguous operation can race an external
                    // write. Always repopulate controls from a new host snapshot.
                    page.refresh(cx);
                }
            });
        }));
        cx.notify();
    }
}
