//! The GPUI desktop owns the selected host and visible route. A host switch
//! gets a fresh selection entity so delayed work cannot edit the new host.

use std::sync::Arc;

use gpui::{AnyView, AppContext as _, Context, IntoElement, Render, Task, Window};
use tokio::runtime::Handle;
use vessel_app_link::paseo::{
    projects::HostId,
    transport::{PaseoClient, PaseoConfig, PaseoConnection, PaseoServer},
};

use super::{
    PageContext, Selection,
    navigation::{Pages, Route},
    projects,
};

mod draw;

enum Connection {
    Connecting,
    Connected,
    Reconnecting(String),
}

/// A host's views survive reconnects while the transport verifies the pinned
/// identity. Replacing the whole scope also drops its connection observer.
struct Scope {
    target: Option<HostId>,
    page: PageContext,
    _watch: Task<()>,
    connection: Connection,
    server: Option<Arc<PaseoServer>>,
    pages: Option<Pages>,
}

impl Scope {
    fn new(
        target: Option<HostId>,
        client: PaseoClient,
        runtime: Handle,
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
                            (Connection::Reconnecting(error.to_string()), None)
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
        Self {
            target,
            page: PageContext {
                client,
                runtime,
                selection: cx.new(|_| Selection::default()),
            },
            _watch: watch,
            connection: Connection::Connecting,
            server: None,
            pages: None,
        }
    }
}

pub(super) struct Desktop {
    manager: Option<PageContext>,
    scope: Option<Scope>,
    hosts: Option<AnyView>,
    route: Route,
    startup_error: Option<&'static str>,
    switch_error: Option<String>,
}

impl Desktop {
    pub(super) fn new(
        endpoint: Result<PaseoConfig, &'static str>,
        runtime: Handle,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        let mut desktop = Self {
            manager: None,
            scope: None,
            hosts: None,
            route: Route::Projects,
            startup_error: None,
            switch_error: None,
        };
        match endpoint {
            Ok(endpoint) => {
                let client = PaseoClient::start(endpoint, &runtime);
                let scope = Scope::new(None, client, runtime, cx);
                desktop.manager = Some(scope.page.clone());
                desktop.scope = Some(scope);
            }
            Err(error) => desktop.startup_error = Some(error),
        }
        desktop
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
        self.scope = Some(Scope::new(target, client, manager.runtime.clone(), cx));
        self.show(Route::Projects, cx);
    }

    fn show(&mut self, route: Route, cx: &mut Context<'_, Self>) {
        self.route = route;
        self.switch_error = None;
        cx.notify();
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
        if let Some(scope) = &mut self.scope
            && let Connection::Connected = scope.connection
            && scope.pages.is_none()
        {
            scope.pages = Some(Pages::new(&scope.page, window, cx));
        }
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
        self.mount(window, cx);
        draw::desktop(self, window, cx)
    }
}
