//! The selected host's Usage view. Network I/O stays on the shell runtime;
//! only the authenticated generation can update a mounted view.

mod inventory;

use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    StatefulInteractiveElement as _, Styled as _, Task, Window, div, px,
};
use tokio::sync::mpsc;
use vessel_app_kit::{Tokens, outline_button, theme::spacing};
use vessel_app_link::paseo::{
    notices::{NoticesError, ReportRead, daemon_usage_enabled, list_usage},
    transport::{PaseoConnection, PaseoError, PaseoGeneration},
};
use vessel_app_view::localization::Translator;

use super::{PageContext, body, usage_card, words};
use inventory::Inventory;

const REPORT_QUEUE: usize = 16;

pub(super) struct Page {
    context: PageContext,
    words: Option<&'static Translator>,
    host: Option<Host>,
    phase: Phase,
    inventory: Inventory,
    opened: bool,
    _connection: Task<()>,
    request: Option<RequestTask>,
}

struct RequestTask {
    _completion: Task<()>,
    abort: tokio::task::AbortHandle,
}

impl Drop for RequestTask {
    fn drop(&mut self) {
        self.abort.abort();
    }
}

#[derive(Clone, Copy)]
struct Host {
    generation: PaseoGeneration,
    policy: Policy,
}

#[derive(Clone, Copy)]
enum Policy {
    Check,
    LegacyDefault,
}

#[derive(Clone, Copy)]
enum Phase {
    Waiting,
    Offline,
    Idle,
    Unsupported,
    Disabled,
    Loading,
    Failed,
    Forbidden,
    Timeout,
    Ready,
}

#[derive(Clone, Copy)]
enum ReadOutcome {
    Ready,
    Disabled,
}

impl Page {
    pub(super) fn new(page: &PageContext, cx: &mut Context<'_, Self>) -> Self {
        let mut connection = page.client.connection();
        let lifetime = cx.spawn(async move |entity, cx| {
            loop {
                let state = connection.borrow_and_update().clone();
                if entity
                    .update(cx, |view, cx| view.connection(state, cx))
                    .is_err()
                    || connection.changed().await.is_err()
                {
                    break;
                }
            }
        });
        Self {
            context: page.clone(),
            words: words(),
            host: None,
            phase: Phase::Waiting,
            inventory: Inventory::default(),
            opened: false,
            _connection: lifetime,
            request: None,
        }
    }

    fn connection(&mut self, state: PaseoConnection, cx: &mut Context<'_, Self>) {
        let (host, phase) = match state {
            PaseoConnection::Connecting => (None, Phase::Waiting),
            PaseoConnection::Disconnected { .. } => (None, Phase::Offline),
            PaseoConnection::Connected { generation, server } => {
                if server.features.usage_sources {
                    let policy = if server.features.usage_setting {
                        Policy::Check
                    } else {
                        Policy::LegacyDefault
                    };
                    (Some(Host { generation, policy }), Phase::Idle)
                } else {
                    (None, Phase::Unsupported)
                }
            }
        };
        let prior = self.host.map(|host| host.generation);
        if prior.is_some() && prior == host.map(|host| host.generation) {
            return;
        }
        self.request = None;
        self.inventory.clear();
        self.host = host;
        self.phase = phase;
        if self.opened && matches!(phase, Phase::Idle) {
            self.fetch(ReportRead::Cached, cx);
        }
        cx.notify();
    }

    fn fetch(&mut self, read: ReportRead, cx: &mut Context<'_, Self>) {
        let Some(host) = self.host else {
            return;
        };
        if matches!(self.phase, Phase::Loading) {
            return;
        }
        let generation = host.generation;
        let client = self.context.client.clone();
        let request = read.clone();
        let (sender, mut receiver) = mpsc::channel(REPORT_QUEUE);
        let run = self.context.runtime.spawn(async move {
            if matches!(host.policy, Policy::Check)
                && !daemon_usage_enabled(&client, generation).await?
            {
                return Ok(ReadOutcome::Disabled);
            }
            list_usage(&client, generation, &request, &sender).await?;
            Ok::<_, NoticesError>(ReadOutcome::Ready)
        });
        self.phase = Phase::Loading;
        self.inventory.discard_pending();
        let abort = run.abort_handle();
        let completion = cx.spawn(async move |entity, cx| {
            while let Some(report) = receiver.recv().await {
                let updated = entity.update(cx, |view, cx| {
                    let is_target = match &read {
                        ReportRead::Cached | ReportRead::RefreshAll => true,
                        ReportRead::RefreshAccount(id) => &report.id == id,
                    };
                    if is_target && view.current(generation) {
                        view.inventory.update(report);
                        cx.notify();
                    }
                });
                if updated.is_err() {
                    return;
                }
            }
            let result = run.await.unwrap_or(Err(NoticesError::UsageCancelled));
            let _applied = entity.update(cx, |view, cx| {
                if view.current(generation) {
                    view.finish(&read, result);
                    cx.notify();
                }
            });
        });
        self.request = Some(RequestTask {
            _completion: completion,
            abort,
        });
        cx.notify();
    }

    fn current(&self, generation: PaseoGeneration) -> bool {
        self.host.is_some_and(|host| host.generation == generation)
            && matches!(&*self.context.client.connection().borrow(), PaseoConnection::Connected { generation: actual, .. } if *actual == generation)
    }

    fn finish(&mut self, read: &ReportRead, result: Result<ReadOutcome, NoticesError>) {
        self.phase = match result {
            Ok(ReadOutcome::Ready) => {
                self.inventory.finish(read);
                Phase::Ready
            }
            Ok(ReadOutcome::Disabled) => {
                self.inventory.clear();
                Phase::Disabled
            }
            Err(error) => {
                self.inventory.discard_pending();
                match error {
                    NoticesError::Transport(PaseoError::PermissionDenied) => {
                        self.inventory.clear();
                        Phase::Forbidden
                    }
                    NoticesError::UsageTimeout
                    | NoticesError::Transport(PaseoError::RequestTimeout) => Phase::Timeout,
                    NoticesError::Transport(_)
                    | NoticesError::Wire(_)
                    | NoticesError::Usage
                    | NoticesError::RequestIdsExhausted
                    | NoticesError::UsageCancelled
                    | NoticesError::UsageLagged
                    | NoticesError::FeedLagged
                    | NoticesError::FeedClosed => Phase::Failed,
                }
            }
        };
    }
}

impl Render for Page {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        // The shell may mount every tab up front. A daemon cache miss can
        // contact a vendor, so initial discovery waits until Usage is shown.
        if !self.opened {
            self.opened = true;
            let entity = cx.weak_entity();
            cx.defer(move |app| {
                let _started = entity.update(app, |view, cx| view.fetch(ReportRead::Cached, cx));
            });
        }
        let Some(words) = self.words else {
            return div().into_any_element();
        };
        let tokens = vessel_app_kit::tokens(cx);
        let page =
            body(words.paseo_notices().usage(), &tokens).child(self.toolbar(words, &tokens, cx));
        let status = status(self.phase, words);
        let details = self
            .inventory
            .selected()
            .map(|report| usage_card::render(report, words, &tokens));
        page.children(status.map(|status| div().text_color(tokens.text_secondary).child(status)))
            .child(
                div()
                    .id("paseo-usage-scroll")
                    .min_h_0()
                    .flex_1()
                    .overflow_y_scroll()
                    .child(self.accounts(&tokens, cx))
                    .children(details)
                    .children(
                        (matches!(self.phase, Phase::Ready) && self.inventory.selected().is_none())
                            .then(|| div().child(words.usage().empty())),
                    ),
            )
            .into_any_element()
    }
}

impl Page {
    fn toolbar(
        &self,
        words: &'static Translator,
        tokens: &Tokens,
        cx: &mut Context<'_, Self>,
    ) -> AnyElement {
        let idle = self.host.is_some() && !matches!(self.phase, Phase::Loading);
        let recover = matches!(
            self.phase,
            Phase::Disabled | Phase::Failed | Phase::Forbidden | Phase::Timeout
        ) && self.inventory.selected().is_none();
        let (label, scope) = if recover {
            (words.usage().retry(), ReportRead::Cached)
        } else {
            (words.usage().refresh_all(), ReportRead::RefreshAll)
        };
        let all = outline_button("paseo-usage-refresh-all", label, idle, tokens);
        let all = if idle {
            all.on_click(cx.listener(move |view, _, _, cx| view.fetch(scope.clone(), cx)))
        } else {
            all
        };
        let one = self.inventory.selected().map(|report| {
            let scope = ReportRead::RefreshAccount(report.id.clone());
            let button = outline_button(
                "paseo-usage-refresh-account",
                words.usage().refresh(),
                idle,
                tokens,
            );
            if idle {
                button.on_click(cx.listener(move |view, _, _, cx| {
                    // A retained element must not refresh a selection from an old frame.
                    if let (ReportRead::RefreshAccount(id), Some(current)) =
                        (&scope, view.inventory.selected())
                        && id == &current.id
                    {
                        view.fetch(scope.clone(), cx);
                    }
                }))
            } else {
                button
            }
        });
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(spacing::S2))
            .child(all)
            .children(one)
            .into_any_element()
    }

    fn accounts(&self, tokens: &Tokens, cx: &mut Context<'_, Self>) -> AnyElement {
        let selected = self.inventory.selected().map(|report| &report.id);
        div()
            .flex()
            .flex_wrap()
            .gap(px(spacing::S2))
            .children(self.inventory.rows().enumerate().map(|(index, report)| {
                let id = report.id.clone();
                let active = selected == Some(&id);
                let label = usage_card::account_title(report);
                let item = outline_button(
                    gpui::SharedString::from(format!("paseo-usage-account-{index}")),
                    label,
                    !active,
                    tokens,
                );
                if active {
                    item
                } else {
                    item.on_click(cx.listener(move |view, _, _, cx| {
                        view.inventory.select(&id);
                        cx.notify();
                    }))
                }
            }))
            .into_any_element()
    }
}

fn status(phase: Phase, words: &'static Translator) -> Option<&'static str> {
    let usage = words.usage();
    let notices = words.paseo_notices();
    match phase {
        Phase::Waiting => Some(notices.connecting()),
        Phase::Offline => Some(usage.offline()),
        Phase::Unsupported => Some(usage.unsupported()),
        Phase::Disabled => Some(notices.usage_disabled()),
        Phase::Loading => Some(usage.loading()),
        Phase::Failed => Some(usage.failed()),
        Phase::Forbidden => Some(usage.forbidden()),
        Phase::Timeout => Some(usage.timeout()),
        Phase::Idle | Phase::Ready => None,
    }
}
