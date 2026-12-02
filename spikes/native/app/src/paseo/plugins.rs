//! The GPUI Plugins route. It owns the selected plugin and binds every
//! read to the current authenticated daemon generation.

mod draw;
mod lifecycle;
mod surfaces;

use gpui::{AnyView, App, AppContext as _, Context, Subscription, Task, Window};
use vessel_app_link::paseo::{
    plugins::{self, Inventory, LogEntry, PluginId},
    transport::{PaseoClient, PaseoConnection, PaseoGeneration},
};
use vessel_app_view::localization::{LanguagePreference, Translator};

use super::PageContext;

/// Mount the plugin inventory at the Paseo shell's Plugins destination.
pub(super) fn mount(page: &PageContext, _window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| Plugins::new(page.clone(), cx)).into()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Connection {
    Connecting,
    Offline,
    Online(PaseoGeneration),
}

impl From<&PaseoConnection> for Connection {
    fn from(state: &PaseoConnection) -> Self {
        match state {
            PaseoConnection::Connecting => Self::Connecting,
            PaseoConnection::Disconnected { .. } => Self::Offline,
            PaseoConnection::Connected { generation, .. } => Self::Online(*generation),
        }
    }
}

enum Read<T> {
    Loading,
    Ready(T),
    Failed,
}

struct Details {
    plugin: PluginId,
    entries: Read<Vec<LogEntry>>,
}

struct Plugins {
    page: PageContext,
    words: Option<&'static Translator>,
    connection: Connection,
    inventory: Read<Inventory>,
    details: Option<Details>,
    lifecycle: lifecycle::Lifecycle,
    surface: Option<surfaces::Open>,
    surface_read: Option<Task<()>>,
    _connection_watch: Task<()>,
    _selection_watch: Subscription,
    inventory_read: Option<Task<()>>,
    log_read: Option<Task<()>>,
}

impl Plugins {
    fn new(page: PageContext, cx: &mut Context<'_, Self>) -> Self {
        let mut connection = page.client.connection();
        let watch = cx.spawn(async move |this, cx| {
            loop {
                let state = Connection::from(&*connection.borrow_and_update());
                if this
                    .update(cx, |page, cx| page.connected(state, cx))
                    .is_err()
                {
                    return;
                }
                if connection.changed().await.is_err() {
                    let _closed =
                        this.update(cx, |page, cx| page.connected(Connection::Offline, cx));
                    return;
                }
            }
        });
        let selection_watch = cx.observe(&page.selection, |page, selection, cx| {
            let workspace = selection.read(cx).workspace_id.clone();
            page.surface_workspace_changed(workspace.as_deref(), cx);
        });
        Self {
            page,
            words: crate::language::Language::new()
                .prepare_saved(LanguagePreference::System)
                .ok(),
            connection: Connection::Connecting,
            inventory: Read::Loading,
            details: None,
            lifecycle: lifecycle::Lifecycle::new(),
            surface: None,
            surface_read: None,
            _connection_watch: watch,
            _selection_watch: selection_watch,
            inventory_read: None,
            log_read: None,
        }
    }

    fn connected(&mut self, connection: Connection, cx: &mut Context<'_, Self>) {
        if self.connection == connection {
            return;
        }
        // A reconnect starts a fresh catalog. Even a reply queued before the
        // socket dropped cannot put old plugin details back on screen.
        self.connection = connection;
        self.lifecycle.disconnected();
        self.inventory = Read::Loading;
        self.inventory_read = None;
        self.close_logs();
        self.close_surface();
        self.refresh(cx);
        cx.notify();
    }

    fn refresh(&mut self, cx: &mut Context<'_, Self>) {
        let Connection::Online(generation) = self.connection else {
            return;
        };
        let client = self.page.client.clone();
        let request_client = client.clone();
        let request = self
            .page
            .runtime
            .spawn(async move { plugins::inventory(&request_client, generation).await });
        self.inventory = Read::Loading;
        self.inventory_read = Some(cx.spawn(async move |this, cx| {
            let reply = request.await;
            let _closed = this.update(cx, |page, cx| {
                if page.accepts(&client, generation) {
                    page.inventory = reply.map_or(Read::Failed, Read::Ready);
                    cx.notify();
                }
            });
        }));
        cx.notify();
    }

    fn close_logs(&mut self) {
        self.log_read = None;
        self.details = None;
    }

    fn show_logs(&mut self, plugin: PluginId, cx: &mut Context<'_, Self>) {
        let Connection::Online(generation) = self.connection else {
            return;
        };
        let client = self.page.client.clone();
        let request_client = client.clone();
        let request_plugin = plugin.clone();
        let request = self.page.runtime.spawn(async move {
            plugins::logs(&request_client, generation, &request_plugin).await
        });
        self.details = Some(Details {
            plugin: plugin.clone(),
            entries: Read::Loading,
        });
        self.log_read = Some(cx.spawn(async move |this, cx| {
            let reply = request.await.ok().and_then(Result::ok);
            let _closed = this.update(cx, |page, cx| {
                if !page.accepts(&client, generation) {
                    return;
                }
                if let Some(details) = page
                    .details
                    .as_mut()
                    .filter(|details| details.plugin == plugin)
                {
                    details.entries = reply.map_or(Read::Failed, Read::Ready);
                    cx.notify();
                }
            });
        }));
        cx.notify();
    }

    fn accepts(&self, client: &PaseoClient, generation: PaseoGeneration) -> bool {
        let online = Connection::Online(generation);
        self.connection == online && Connection::from(&*client.connection().borrow()) == online
    }
}
