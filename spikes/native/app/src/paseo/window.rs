//! The GPUI desktop owns the selected host and visible route. A host switch
//! gets a fresh selection entity so delayed work cannot edit the new host.

use std::sync::Arc;

use gpui::{
    AnyView, AppContext as _, Context, Entity, IntoElement, Render, Subscription, Task, Window,
};
use tokio::{runtime::Handle, sync::watch};
use vessel_app_link::paseo::{
    projects::HostId,
    transport::{PaseoClient, PaseoConnection, PaseoError, PaseoServer},
};

use super::{
    PageContext, Selection, WorkspaceRestore,
    config::{Endpoint, LocalEndpoint},
    desktop_entry::{LaunchInbox, workspace::LocalDesktop},
    navigation::{Pages, Route},
    notices, projects,
    settings::local_preferences,
};

mod draw;
mod keyboard;
mod launch;
mod start;

enum Connection {
    Connecting,
    Connected,
    Reconnecting(PaseoError),
}

/// A host's views survive reconnects while the transport verifies the pinned
/// identity. Replacing the whole scope also drops its connection observer.
struct Scope {
    target: Option<HostId>,
    page: PageContext,
    _watch: Task<()>,
    _selection: Subscription,
    connection: Connection,
    server: Option<Arc<PaseoServer>>,
    pages: Option<Pages>,
    workspace_tabs: Option<AnyView>,
}

impl Scope {
    fn new(
        target: Option<HostId>,
        client: PaseoClient,
        runtime: Handle,
        desktop: Option<LocalDesktop>,
        restore: WorkspaceRestore,
        cx: &mut Context<'_, Desktop>,
    ) -> Self {
        let mut states = client.connection();
        let watch = cx.spawn(async move |this, cx| {
            loop {
                let (connection, server) = {
                    let state = states.borrow_and_update();
                    match &*state {
                        PaseoConnection::Connecting => (Connection::Connecting, None),
                        PaseoConnection::Connected { server, .. } => {
                            (Connection::Connected, Some(Arc::clone(server)))
                        }
                        PaseoConnection::Disconnected { error, .. } => {
                            (Connection::Reconnecting(*error), None)
                        }
                    }
                };
                if this
                    .update(cx, |this, cx| {
                        this.update_connection(connection, server, cx);
                    })
                    .is_err()
                    || states.changed().await.is_err()
                {
                    break;
                }
            }
        });
        let selection = cx.new(|_| Selection::default());
        let observe = cx.observe(&selection, |desktop, selected, cx| {
            desktop.selection_changed(&selected, cx);
        });
        Self {
            target,
            page: PageContext {
                client,
                runtime,
                selection,
                workspace_restore: cx.new(|_| restore),
                local_desktop: desktop,
            },
            _watch: watch,
            _selection: observe,
            connection: Connection::Connecting,
            server: None,
            pages: None,
            workspace_tabs: None,
        }
    }
}

pub(super) struct Desktop {
    runtime: Handle,
    keyboard: keyboard::Keyboard,
    manager: Option<PageContext>,
    scope: Option<Scope>,
    hosts: Option<AnyView>,
    route: Route,
    startup_error: Option<&'static str>,
    switch_error: Option<String>,
    local: Option<LocalEndpoint>,
    start: start::Start,
    launch_task: Option<Task<()>>,
    navigation: watch::Sender<()>,
}

impl Desktop {
    pub(super) fn new(
        endpoint: Result<Endpoint, &'static str>,
        runtime: Handle,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        let mut desktop = Self {
            runtime: runtime.clone(),
            keyboard: keyboard::Keyboard::default(),
            manager: None,
            scope: None,
            hosts: None,
            route: Route::Projects,
            startup_error: None,
            switch_error: None,
            local: None,
            start: start::Start::default(),
            launch_task: None,
            navigation: watch::Sender::new(()),
        };
        match endpoint {
            Ok(endpoint) => {
                desktop.local = endpoint.local;
                let client = PaseoClient::start(endpoint.transport, &runtime);
                let local = desktop
                    .local
                    .as_ref()
                    .map(|_| LocalDesktop::new(&client, desktop.navigation.subscribe()));
                let scope = Scope::new(
                    None,
                    client,
                    runtime,
                    local,
                    WorkspaceRestore::Available,
                    cx,
                );
                desktop.manager = Some(scope.page.clone());
                desktop.scope = Some(scope);
            }
            Err(error) => desktop.startup_error = Some(error),
        }
        desktop
    }

    pub(super) fn track_window(
        &mut self,
        inbox: LaunchInbox,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        // A cold argv or URL event may be queued before the first GPUI
        // frame. It gets priority over validating the saved workspace.
        if inbox.has_newer() {
            self.prevent_workspace_restore(cx);
        }
        drop(self.launch_task.replace(launch::follow(inbox, window, cx)));
        cx.observe_global::<local_preferences::LocalPreferences>(|_, cx| cx.notify())
            .detach();
        cx.observe_window_appearance(window, |_, window, cx| {
            local_preferences::apply_palette(window.appearance(), cx);
        })
        .detach();
        cx.observe_window_activation(window, |_, _, cx| cx.notify())
            .detach();
    }

    fn selection_changed(&mut self, selected: &Entity<Selection>, cx: &mut Context<'_, Self>) {
        if self
            .scope
            .as_ref()
            .is_none_or(|scope| &scope.page.selection != selected)
        {
            return;
        }
        if self.route == Route::Projects && selected.read(cx).agent_id.is_some() {
            self.show(Route::Agents, cx);
        } else {
            self.changed_navigation(cx);
        }
    }

    fn prevent_workspace_restore(&self, cx: &mut Context<'_, Self>) {
        if let Some(scope) = &self.scope {
            scope.page.prevent_workspace_restore(cx);
        }
    }

    fn changed_navigation(&mut self, cx: &mut Context<'_, Self>) {
        self.prevent_workspace_restore(cx);
        self.navigation.send_modify(|()| {});
        cx.notify();
    }

    fn update_connection(
        &mut self,
        connection: Connection,
        server: Option<Arc<PaseoServer>>,
        cx: &mut Context<'_, Self>,
    ) {
        if let Some(scope) = &mut self.scope {
            scope.connection = connection;
            if let Some(server) = server {
                scope.server = Some(server);
                if scope.target.is_none() {
                    self.start.connected();
                }
            }
            cx.notify();
        }
    }

    fn select_host(&mut self, host: &HostId, cx: &mut Context<'_, Self>) {
        let Some(manager) = &self.manager else {
            return;
        };
        // The host picker belongs to this authenticated manager. A stale row
        // from before disconnect must not nominate a new connection.
        let target = {
            let snapshot = manager.client.connection();
            let current = snapshot.borrow();
            let PaseoConnection::Connected { server, .. } = &*current else {
                return;
            };
            let manager_id: &str = server.server_id.as_ref();
            (manager_id != host.as_str()).then(|| host.clone())
        };
        if self
            .scope
            .as_ref()
            .is_some_and(|scope| scope.target == target)
        {
            self.show(Route::Projects, cx);
            return;
        }
        let client = match &target {
            None => manager.client.clone(),
            Some(host) => match manager.client.routed(host.as_str(), &manager.runtime) {
                Ok(client) => client,
                Err(error) => {
                    self.switch_error = Some(error.to_string());
                    cx.notify();
                    return;
                }
            },
        };
        self.activate_scope(target, client, manager.runtime.clone(), cx);
        self.show(Route::Projects, cx);
    }

    fn activate_scope(
        &mut self,
        target: Option<HostId>,
        client: PaseoClient,
        runtime: Handle,
        cx: &mut Context<'_, Self>,
    ) {
        notices::viewing_agent(cx, None);
        // Explicit host selection still hydrates that host's tab list.
        // Its saved active workspace cannot replace the requested route.
        let desktop = self
            .local
            .as_ref()
            .and_then(|_| {
                self.manager
                    .as_ref()?
                    .local_desktop
                    .as_ref()?
                    .for_client(&client)
            })
            .cloned();
        self.scope = Some(Scope::new(
            target,
            client,
            runtime,
            desktop,
            WorkspaceRestore::Blocked,
            cx,
        ));
    }

    fn show(&mut self, route: Route, cx: &mut Context<'_, Self>) {
        self.keyboard.route_changed(self.route, route);
        self.route = route;
        self.switch_error = None;
        self.changed_navigation(cx);
    }

    fn mount(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        if self.hosts.is_none()
            && let Some(manager) = &self.manager
        {
            let this = cx.weak_entity();
            self.hosts = Some(projects::mount_hosts(
                manager,
                move |host, cx| {
                    let _updated = this.update(cx, |this, cx| this.select_host(&host, cx));
                },
                cx,
            ));
        }
        // Retain offline local Settings. The domain clients still gate
        // requests on their own authenticated connection generation.
        if let Some(scope) = &mut self.scope {
            if scope.pages.is_none() {
                let pages = Pages::new(&scope.page, window, cx);
                cx.observe(pages.projects(), |desktop, _, cx| {
                    if desktop.keyboard.is_open() {
                        cx.notify();
                    }
                })
                .detach();
                scope.pages = Some(pages);
            }
            if scope.workspace_tabs.is_none() && matches!(scope.connection, Connection::Connected) {
                scope.workspace_tabs = Some(projects::mount_workspace_tabs(&scope.page, cx));
            }
        }
    }

    fn workspace_tabs(&self) -> Option<&AnyView> {
        self.scope.as_ref()?.workspace_tabs.as_ref()
    }

    fn page(&self) -> Option<AnyView> {
        if self.route == Route::Hosts {
            return self.hosts.clone();
        }
        self.scope.as_ref()?.pages.as_ref()?.get(self.route)
    }
}

impl Render for Desktop {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        self.keyboard.mount(window, cx);
        self.mount(window, cx);
        let viewed = if self.route == Route::Agents && window.is_window_active() {
            self.scope
                .as_ref()
                .and_then(|scope| {
                    if matches!(scope.connection, Connection::Connected) {
                        scope.page.selection.read(cx).agent_id.as_deref()
                    } else {
                        None
                    }
                })
                .map(str::to_owned)
        } else {
            None
        };
        notices::viewing_agent(cx, viewed.as_deref());
        draw::desktop(self, window, cx)
    }
}
