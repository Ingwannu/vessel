//! Present the managing daemon's registered host directory. The shell owns
//! connection activation so every mounted page switches together.

use gpui::{
    AnyView, App, AppContext as _, Context, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, Task, Window, div,
    prelude::FluentBuilder as _, px,
};
use vessel_app_kit::{flow_sheet::flow_error, outline_button, theme::spacing, tokens};
use vessel_app_link::paseo::{
    projects::{HostDirectory, HostId, HostStatus, ProjectDirectory},
    transport::{PaseoConnection, PaseoGeneration},
};

use crate::paseo::PageContext;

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
    pending: Option<Task<()>>,
    error: Option<String>,
    _connection: Task<()>,
}

impl HostsPage {
    fn new(page: PageContext, select: Box<SelectHost>, cx: &mut Context<'_, Self>) -> Self {
        let connection_task = connection::follow(&page.client, Self::connection_changed, cx);
        Self {
            page,
            select,
            generation: None,
            directory: None,
            pending: None,
            error: None,
            _connection: connection_task,
        }
    }

    fn connection_changed(&mut self, state: &PaseoConnection, cx: &mut Context<'_, Self>) {
        let generation = connection::generation(state);
        if self.generation != generation {
            self.generation = generation;
            self.directory = None;
            self.error = None;
            self.pending = None;
            self.refresh(cx);
        }
        cx.notify();
    }

    fn refresh(&mut self, cx: &mut Context<'_, Self>) {
        let Some(generation) = self.generation else {
            return;
        };
        if self.pending.is_some() {
            return;
        }
        self.error = None;
        let directory = ProjectDirectory::new(self.page.client.clone(), generation);
        let request = self
            .page
            .runtime
            .spawn(async move { directory.hosts().await });
        self.pending = Some(cx.spawn(async move |this, cx| {
            let result = match request.await {
                Ok(result) => result.map_err(|error| error.to_string()),
                Err(_) => Err("Host list request stopped".to_owned()),
            };
            let _updated = this.update(cx, |this, cx| {
                if connection::is_current(&this.page.client, generation) {
                    this.completed(result, cx);
                }
            });
        }));
        cx.notify();
    }

    fn completed(&mut self, result: Result<HostDirectory, String>, cx: &mut Context<'_, Self>) {
        self.pending = None;
        match result {
            Ok(directory) => self.directory = Some(directory),
            Err(error) => self.error = Some(error),
        }
        cx.notify();
    }
}

impl Render for HostsPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let tokens = tokens(cx);
        let ready = self.generation.is_some() && self.pending.is_none();
        let refresh = outline_button("paseo-hosts-refresh", "Refresh hosts", ready, &tokens)
            .debug_selector(|| "paseo-hosts-refresh".to_owned())
            .when(ready, |row| {
                row.on_click(cx.listener(|this, _, _, cx| this.refresh(cx)))
            });
        let mut page = div()
            .id("paseo-host-directory")
            .min_h_0()
            .overflow_y_scroll()
            .p(px(spacing::S3))
            .bg(tokens.bg_shell)
            .text_color(tokens.text_primary)
            .child(section().child(heading("Hosts")).child(refresh));
        if let Some(error) = &self.error {
            page = page.child(flow_error(error.clone(), &tokens));
        }
        if self.pending.is_some() {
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
    fn rows(
        directory: &HostDirectory,
        ready: bool,
        tokens: &vessel_app_kit::Tokens,
        cx: &Context<'_, Self>,
    ) -> gpui::Div {
        let manager = directory.server_id().clone();
        let self_label = format!("Local daemon · {}", directory.label());
        let mut rows = section().child(
            outline_button("paseo-host-manager", self_label, ready, tokens)
                .debug_selector(|| "paseo-host-manager".to_owned())
                .when(ready, |row| {
                    row.on_click(
                        cx.listener(move |this, _, _, cx| (this.select)(manager.clone(), cx)),
                    )
                }),
        );
        for target in &directory.hosts {
            let id = target.server_id.clone();
            let label = target
                .label
                .as_deref()
                .or_else(|| id.as_ref().map(HostId::as_str))
                .unwrap_or("Registered host");
            let label = format!("{label} · {}", status(target.status));
            if let Some(id) = id.filter(|id| {
                ready && target.status == HostStatus::Online && id != directory.server_id()
            }) {
                let key = format!("paseo-host-{}", id.as_str());
                rows = rows.child(
                    outline_button(key.clone(), label, true, tokens)
                        .debug_selector(move || key.clone())
                        .on_click(cx.listener(move |this, _, _, cx| (this.select)(id.clone(), cx))),
                );
            } else {
                rows = rows.child(note(label, tokens));
            }
        }
        rows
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
