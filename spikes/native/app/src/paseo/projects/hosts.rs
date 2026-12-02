//! Present and enroll the managing daemon's registered destinations. The shell
//! still owns activation, so every workspace page switches to one verified route.

use gpui::{
    AnyView, App, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, Subscription, Task,
    Window, div, prelude::FluentBuilder as _, px,
};
use vessel_app_kit::{flow_sheet::flow_error, outline_button, theme::spacing, tokens};
use vessel_app_link::paseo::{
    host_setup::{HostWatch, SetupError},
    projects::{HostDirectory, HostId, HostStatus},
    transport::{PaseoConnection, PaseoError, PaseoGeneration},
};

use crate::paseo::{
    PageContext,
    host_setup::{Registration, RegistrationChanged, mount_pair_device},
};

use super::{
    connection,
    draw::{heading, note, section},
};

type SelectHost = dyn Fn(HostId, &mut App);

pub(in crate::paseo) fn mount_hosts(
    page: &PageContext,
    select: impl Fn(HostId, &mut App) + 'static,
    cx: &mut App,
) -> AnyView {
    cx.new(|cx| HostsPage::new(page.clone(), Box::new(select), cx))
        .into()
}

struct HostsPage {
    page: PageContext,
    select: Box<SelectHost>,
    generation: Option<PaseoGeneration>,
    directory: Option<HostDirectory>,
    watch: Option<Task<()>>,
    loading: bool,
    attempt: u64,
    error: Option<SetupError>,
    panel: Panel,
    _connection: Task<()>,
}

#[derive(Default)]
enum Panel {
    #[default]
    Directory,
    Register {
        view: Entity<Registration>,
        _update: Subscription,
    },
    Pair(AnyView),
}

impl HostsPage {
    fn new(page: PageContext, select: Box<SelectHost>, cx: &mut Context<'_, Self>) -> Self {
        let connection_task = connection::follow(&page.client, Self::connection_changed, cx);
        Self {
            page,
            select,
            generation: None,
            directory: None,
            watch: None,
            loading: false,
            attempt: 0,
            error: None,
            panel: Panel::Directory,
            _connection: connection_task,
        }
    }

    fn connection_changed(&mut self, state: &PaseoConnection, cx: &mut Context<'_, Self>) {
        let generation = connection::generation(state);
        if self.generation != generation {
            self.generation = generation;
            self.directory = None;
            self.error = None;
            self.watch = None;
            self.loading = false;
            self.refresh(cx);
        }
        cx.notify();
    }

    fn refresh(&mut self, cx: &mut Context<'_, Self>) {
        let Some(generation) = self.generation else {
            return;
        };
        self.watch = None;
        self.loading = true;
        self.error = None;
        self.attempt = self.attempt.saturating_add(1);
        let attempt = self.attempt;
        let client = self.page.client.clone();
        let runtime = self.page.runtime.clone();
        let open = self
            .page
            .runtime
            .spawn(async move { HostWatch::open(client, runtime, generation).await });
        self.watch = Some(cx.spawn(async move |this, cx| {
            let (snapshot, mut watch) =
                match open.await.unwrap_or(Err(PaseoError::Disconnected.into())) {
                    Ok(opened) => opened,
                    Err(error) => {
                        let _updated = this.update(cx, |this, cx| {
                            this.apply(generation, attempt, Err(error), cx);
                        });
                        return;
                    }
                };
            if this
                .update(cx, |this, cx| {
                    this.apply(generation, attempt, Ok(snapshot), cx);
                })
                .is_err()
            {
                return;
            }
            loop {
                let update = watch.next().await;
                let finished = update.is_err();
                if this
                    .update(cx, |this, cx| this.apply(generation, attempt, update, cx))
                    .is_err()
                    || finished
                {
                    break;
                }
            }
        }));
        cx.notify();
    }

    fn apply(
        &mut self,
        generation: PaseoGeneration,
        attempt: u64,
        result: Result<HostDirectory, SetupError>,
        cx: &mut Context<'_, Self>,
    ) {
        if self.attempt != attempt || !connection::is_current(&self.page.client, generation) {
            return;
        }
        self.loading = false;
        match result {
            Ok(directory) => {
                let valid = matches!(&*self.page.client.connection().borrow(),
                    PaseoConnection::Connected { server, .. } if server.server_id == directory.server_id().as_str());
                if valid {
                    self.directory = Some(directory);
                } else {
                    self.directory = None;
                    self.error = Some(PaseoError::IdentityMismatch.into());
                }
            }
            Err(SetupError::Transport(PaseoError::EventLagged)) => {
                self.directory = None;
                self.refresh(cx);
            }
            Err(error) => {
                self.watch = None;
                self.directory = None;
                self.error = Some(error);
            }
        }
        cx.notify();
    }

    fn register(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let view = cx.new(|cx| Registration::new(self.page.clone(), window, cx));
        let update = cx.subscribe(&view, |this, _, _: &RegistrationChanged, cx| {
            if this.watch.is_none() || this.error.is_some() {
                this.refresh(cx);
            }
        });
        self.panel = Panel::Register {
            view,
            _update: update,
        };
        cx.notify();
    }

    fn verified_destination(&self, target: &HostId) -> bool {
        self.generation
            .is_some_and(|generation| connection::is_current(&self.page.client, generation))
            && self.directory.as_ref().is_some_and(|directory| {
                directory
                    .hosts
                    .iter()
                    .find(|entry| entry.server_id.as_ref() == Some(target))
                    .is_some_and(|entry| entry.verified_server_id() == Some(target))
            })
    }

    fn pair(&mut self, target: Option<&HostId>, cx: &mut Context<'_, Self>) {
        let mut context = self.page.clone();
        if let Some(target) = target {
            if !self.verified_destination(target) {
                return;
            }
            match context.client.routed(target.as_str(), &context.runtime) {
                Ok(client) => context.client = client,
                Err(error) => {
                    self.error = Some(error.into());
                    cx.notify();
                    return;
                }
            }
        }
        self.panel = Panel::Pair(mount_pair_device(&context, cx));
        cx.notify();
    }
}

impl Render for HostsPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let tokens = tokens(cx);
        let ready = self.generation.is_some() && !self.loading;
        let mut page = div()
            .id("paseo-host-directory")
            .min_h_0()
            .overflow_y_scroll()
            .p(px(spacing::S3))
            .bg(tokens.bg_shell)
            .text_color(tokens.text_primary);
        match &self.panel {
            Panel::Register { view, .. } => {
                return page.child(Self::back(&tokens, cx)).child(view.clone());
            }
            Panel::Pair(view) => return page.child(Self::back(&tokens, cx)).child(view.clone()),
            Panel::Directory => {}
        }
        page = page.child(
            section()
                .child(heading("Hosts"))
                .child(
                    outline_button("paseo-hosts-refresh", "Refresh hosts", ready, &tokens)
                        .debug_selector(|| "paseo-hosts-refresh".to_owned())
                        .when(ready, |row| {
                            row.on_click(cx.listener(|this, _, _, cx| this.refresh(cx)))
                        }),
                )
                .child(
                    outline_button("paseo-hosts-add", "Add host", ready, &tokens)
                        .debug_selector(|| "paseo-hosts-add".to_owned())
                        .when(ready, |row| {
                            row.on_click(
                                cx.listener(|this, _, window, cx| this.register(window, cx)),
                            )
                        }),
                ),
        );
        if let Some(error) = self.error {
            page = page.child(flow_error(error.to_string(), &tokens));
        }
        if self.loading {
            page = page.child(note("Loading hosts…", &tokens));
        }
        page.children(
            self.directory
                .as_ref()
                .map(|directory| Self::rows(directory, ready, &tokens, cx)),
        )
    }
}

impl HostsPage {
    fn back(tokens: &vessel_app_kit::Tokens, cx: &Context<'_, Self>) -> gpui::Stateful<gpui::Div> {
        outline_button("paseo-hosts-back", "Back to Hosts", true, tokens).on_click(cx.listener(
            |this, _, _, cx| {
                this.panel = Panel::Directory;
                cx.notify();
            },
        ))
    }

    fn rows(
        directory: &HostDirectory,
        ready: bool,
        tokens: &vessel_app_kit::Tokens,
        cx: &Context<'_, Self>,
    ) -> gpui::Div {
        let manager = directory.server_id().clone();
        let self_label = format!("Local daemon · {}", directory.label());
        let mut rows = section()
            .child(
                outline_button("paseo-host-manager", self_label, ready, tokens)
                    .debug_selector(|| "paseo-host-manager".to_owned())
                    .when(ready, |row| {
                        row.on_click(
                            cx.listener(move |this, _, _, cx| (this.select)(manager.clone(), cx)),
                        )
                    }),
            )
            .child(
                outline_button(
                    "paseo-pair-local",
                    "Pair device with local daemon",
                    ready,
                    tokens,
                )
                .debug_selector(|| "paseo-pair-local".to_owned())
                .when(ready, |row| {
                    row.on_click(cx.listener(|this, _, _, cx| this.pair(None, cx)))
                }),
            );
        for target in &directory.hosts {
            let name = target
                .label
                .as_deref()
                .or_else(|| target.server_id.as_ref().map(HostId::as_str))
                .unwrap_or("Registered host");
            if target.identity_mismatch() {
                rows = rows.child(note(
                    format!("{name} · Daemon ID differs from the reviewed pairing link"),
                    tokens,
                ));
            } else if let Some(id) = target
                .verified_server_id()
                .filter(|id| ready && *id != directory.server_id())
            {
                rows = rows.child(Self::host_row(id, name, tokens, cx));
            } else {
                rows = rows.child(note(format!("{name} · {}", status(target.status)), tokens));
            }
        }
        rows
    }

    fn host_row(
        id: &HostId,
        name: &str,
        tokens: &vessel_app_kit::Tokens,
        cx: &Context<'_, Self>,
    ) -> gpui::Div {
        let select = id.clone();
        let pair = id.clone();
        let key = format!("paseo-host-{}", id.as_str());
        let pairing_key = format!("paseo-pair-host-{}", id.as_str());
        section()
            .child(
                outline_button(key.clone(), format!("{name} · Online"), true, tokens)
                    .debug_selector(move || key.clone())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.verified_destination(&select) {
                            (this.select)(select.clone(), cx);
                        }
                    })),
            )
            .child(note(format!("Daemon ID {}", id.as_str()), tokens))
            .child(
                outline_button(pairing_key.clone(), "Pair device", true, tokens)
                    .debug_selector(move || pairing_key.clone())
                    .on_click(cx.listener(move |this, _, _, cx| this.pair(Some(&pair), cx))),
            )
    }
}

fn status(status: HostStatus) -> &'static str {
    match status {
        HostStatus::Connecting => "Connecting",
        HostStatus::Online => "Online",
        HostStatus::Offline => "Offline",
        HostStatus::Error => "Unavailable",
        HostStatus::Disabled => "Disabled",
        HostStatus::Unknown => "Unknown",
    }
}
