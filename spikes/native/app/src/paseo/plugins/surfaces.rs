//! Fixed native renderers for three contributions in the pinned v1 fork.
//! Daemon bundles cannot register callbacks or inject an embed into GPUI.

mod draw;
mod workspaces;

use gpui::{AnyView, Context};
use vessel_app_link::paseo::plugins::{
    self, CounterValue, ListedAgents, NativeContribution, PluginId,
};

use super::{Connection, Plugins, Read};

pub(super) use draw::{label, render};

pub(super) struct Open {
    plugin: PluginId,
    body: Body,
}

enum Body {
    HostAgents(Option<Read<ListedAgents>>),
    WorkspaceSidebar(AnyView),
    Counter {
        workspace: Option<String>,
        last: Option<CounterValue>,
        state: Option<Read<()>>,
    },
}

enum Action {
    ListAgents,
    Increment(u32),
}

enum Reply {
    Agents(ListedAgents),
    Counter(CounterValue),
}

impl Plugins {
    pub(super) fn open_surface(
        &mut self,
        plugin: PluginId,
        route: NativeContribution,
        cx: &mut Context<'_, Self>,
    ) {
        let (Connection::Online(generation), Read::Ready(inventory)) =
            (self.connection, &self.inventory)
        else {
            return;
        };
        if !self.accepts(&self.page.client, generation)
            || !inventory
                .plugins
                .iter()
                .any(|row| row.id == plugin && NativeContribution::for_plugin(row) == Some(route))
        {
            return;
        }
        // The only sidebar renderer uses the shared project directory and
        // selection operations. The counter is available in a workspace.
        let body = match route {
            NativeContribution::HostAgents => Body::HostAgents(None),
            NativeContribution::WorkspaceSidebar => {
                Body::WorkspaceSidebar(workspaces::mount(&self.page, generation, self.words, cx))
            }
            NativeContribution::WorkspaceCounter => Body::Counter {
                workspace: self.page.selection.read(cx).workspace_id.clone(),
                last: None,
                state: None,
            },
        };
        self.close_logs();
        self.surface = Some(Open { plugin, body });
        cx.notify();
    }

    pub(super) fn close_surface(&mut self) {
        self.surface_read = None;
        self.surface = None;
    }

    pub(super) fn surface_workspace_changed(
        &mut self,
        workspace: Option<&str>,
        cx: &mut Context<'_, Self>,
    ) {
        if self.surface.as_ref().is_some_and(|open| {
            matches!(&open.body, Body::Counter { workspace: captured, .. } if captured.as_deref() != workspace)
        }) {
            self.close_surface();
            cx.notify();
        }
    }

    fn run_surface(&mut self, cx: &mut Context<'_, Self>) {
        let (Connection::Online(generation), Some(open)) = (self.connection, self.surface.as_mut())
        else {
            return;
        };
        if self.surface_read.is_some() {
            return;
        }
        let workspace = self.page.selection.read(cx).workspace_id.as_deref();
        let Some(action) = open.begin(workspace) else {
            return;
        };
        let plugin = open.plugin.clone();
        let argument = plugin.clone();
        let client = self.page.client.clone();
        let request_client = client.clone();
        let request = self.page.runtime.spawn(async move {
            match action {
                Action::ListAgents => {
                    plugins::list_host_agents(&request_client, generation, &argument)
                        .await
                        .map(Reply::Agents)
                }
                Action::Increment(value) => {
                    plugins::increment_counter(&request_client, generation, &argument, value)
                        .await
                        .map(Reply::Counter)
                }
            }
        });
        self.surface_read = Some(cx.spawn(async move |this, cx| {
            let result = request.await.ok().and_then(Result::ok);
            let _closed = this.update(cx, |page, cx| {
                if page.accepts(&client, generation)
                    && let Some(open) = page.surface.as_mut().filter(|open| open.plugin == plugin)
                {
                    page.surface_read = None;
                    open.finish(result);
                    cx.notify();
                }
            });
        }));
        cx.notify();
    }
}

impl Open {
    fn begin(&mut self, current_workspace: Option<&str>) -> Option<Action> {
        match &mut self.body {
            Body::HostAgents(state) => {
                *state = Some(Read::Loading);
                Some(Action::ListAgents)
            }
            Body::Counter {
                workspace,
                last,
                state,
            } => {
                if workspace.is_none() || workspace.as_deref() != current_workspace {
                    return None;
                }
                *state = Some(Read::Loading);
                Some(Action::Increment(
                    last.as_ref().map_or(0, |reply| reply.value),
                ))
            }
            Body::WorkspaceSidebar(_) => None,
        }
    }

    fn finish(&mut self, reply: Option<Reply>) {
        match (&mut self.body, reply) {
            (Body::HostAgents(state), Some(Reply::Agents(agents))) => {
                *state = Some(Read::Ready(agents));
            }
            (Body::HostAgents(state), None | Some(Reply::Counter(_))) => {
                *state = Some(Read::Failed);
            }
            (Body::Counter { last, state, .. }, Some(Reply::Counter(counter))) => {
                *last = Some(counter);
                *state = Some(Read::Ready(()));
            }
            (Body::Counter { state, .. }, None | Some(Reply::Agents(_))) => {
                *state = Some(Read::Failed);
            }
            (Body::WorkspaceSidebar(_), _) => {}
        }
    }
}
