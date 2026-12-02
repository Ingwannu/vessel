//! A per-host desktop activity list. Keep its cursor alive across tab changes
//! and its history in memory because the daemon does not offer notice replay.

use std::collections::VecDeque;

use gpui::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    StatefulInteractiveElement as _, Styled as _, Task, WeakEntity, Window, div, px,
};
use tokio::sync::watch;
use vessel_app_kit::{Type, TypeExt, outline_button, settings, theme::spacing};
use vessel_app_link::paseo::{
    notices::{Attention, AttentionKind, Feed, NoticeTopics, NoticesError},
    transport::PaseoConnection,
};
use vessel_app_view::localization::Translator;

use super::{PageContext, body, words};

const MAX_NOTICES: usize = 80;

pub(super) struct Page {
    context: PageContext,
    words: Option<&'static Translator>,
    state: State,
    rows: VecDeque<Attention>,
    missed: bool,
    listener: Task<()>,
}

#[derive(Clone, Copy)]
enum State {
    Connecting,
    Offline,
    Subscribing,
    Listening,
    Unavailable,
}

impl Page {
    pub(super) fn new(page: &PageContext, cx: &mut Context<'_, Self>) -> Self {
        Self {
            context: page.clone(),
            words: words(),
            state: State::Connecting,
            rows: VecDeque::new(),
            missed: false,
            listener: start(page, cx),
        }
    }

    fn transition(&mut self, state: State, cx: &mut Context<'_, Self>) {
        if matches!(self.state, State::Listening) && !matches!(state, State::Listening) {
            self.missed = true;
        }
        self.state = state;
        cx.notify();
    }

    fn record(&mut self, notice: Attention, cx: &mut Context<'_, Self>) {
        if self.rows.len() == MAX_NOTICES {
            let _expired = self.rows.pop_back();
        }
        self.rows.push_front(notice);
        cx.notify();
    }

    fn retry(&mut self, cx: &mut Context<'_, Self>) {
        if matches!(self.state, State::Unavailable) {
            self.transition(State::Subscribing, cx);
            self.listener = start(&self.context, cx);
        }
    }
}

fn start(page: &PageContext, cx: &mut Context<'_, Page>) -> Task<()> {
    let page = page.clone();
    cx.spawn(async move |entity, cx| {
        let mut connection = page.client.connection();
        loop {
            let state = connection.borrow_and_update().clone();
            let next = match &state {
                PaseoConnection::Connecting => State::Connecting,
                PaseoConnection::Disconnected { .. } => State::Offline,
                PaseoConnection::Connected { .. } => State::Subscribing,
            };
            if entity
                .update(cx, |view, cx| view.transition(next, cx))
                .is_err()
            {
                break;
            }
            if let PaseoConnection::Connected { generation, server } = state {
                let topics = if server.features.plugin_notifications {
                    NoticeTopics::CoreAndPlugins
                } else {
                    NoticeTopics::Core
                };
                let start = page.runtime.spawn(Feed::open(
                    page.client.clone(),
                    page.runtime.clone(),
                    generation,
                    topics,
                ));
                let feed = tokio::select! {
                    result = start => result.ok().and_then(Result::ok),
                    changed = connection.changed() => {
                        if changed.is_err() {
                            break;
                        }
                        continue;
                    }
                };
                if let Some(feed) = feed {
                    // The change future is selected with the live read below.
                    if !listen(feed, &mut connection, &entity, cx).await {
                        break;
                    }
                    continue;
                }
                if entity
                    .update(cx, |view, cx| view.transition(State::Unavailable, cx))
                    .is_err()
                {
                    break;
                }
            }
            if connection.changed().await.is_err() {
                break;
            }
        }
    })
}

async fn listen(
    mut feed: Feed,
    connection: &mut watch::Receiver<PaseoConnection>,
    entity: &WeakEntity<Page>,
    cx: &mut gpui::AsyncApp,
) -> bool {
    if entity
        .update(cx, |view, cx| view.transition(State::Listening, cx))
        .is_err()
    {
        return false;
    }
    loop {
        tokio::select! {
            changed = connection.changed() => return changed.is_ok(),
            event = feed.next_event() => {
                let updated = match event {
                    Ok(attention) => entity.update(cx, |view, cx| view.record(attention, cx)),
                    Err(NoticesError::FeedLagged | NoticesError::Wire(_)) =>
                        entity.update(cx, |view, cx| { view.missed = true; cx.notify(); }),
                    Err(_closed) => {
                        let _offline = entity.update(cx, |view, cx| view.transition(State::Offline, cx));
                        return false;
                    }
                };
                if updated.is_err() {
                    return false;
                }
            }
        }
    }
}

impl Render for Page {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let Some(words) = self.words else {
            return div().into_any_element();
        };
        let labels = words.paseo_notices();
        let tokens = vessel_app_kit::tokens(cx);
        let status = match self.state {
            State::Connecting => labels.connecting(),
            State::Offline => labels.offline(),
            State::Subscribing => labels.subscribing(),
            State::Listening => labels.listening(),
            State::Unavailable => labels.feed_failed(),
        };
        let retry = matches!(self.state, State::Unavailable).then(|| {
            outline_button("paseo-notices-retry", words.usage().retry(), true, &tokens)
                .on_click(cx.listener(|view, _, _, cx| view.retry(cx)))
        });
        let empty = self
            .rows
            .is_empty()
            .then(|| div().child(labels.no_notices()));
        let offset = *chrono::Local::now().offset();
        let rows = self.rows.iter().enumerate().map(|(index, notice)| {
            settings::row_at(
                title(notice, words).to_owned(),
                notice.body.clone().map(Into::into),
                None,
                notice.occurred_at.map(|at| {
                    div()
                        .type_(Type::Meta)
                        .text_color(tokens.text_secondary)
                        .child(vessel_app_view::usage::timestamp(at, offset, words))
                        .into_any_element()
                }),
                index == 0,
                true,
                &tokens,
            )
        });
        body(labels.notifications(), &tokens)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::S2))
                    .child(div().text_color(tokens.text_secondary).child(status))
                    .children(retry),
            )
            .children(self.missed.then(|| {
                div()
                    .type_(Type::Meta)
                    .text_color(tokens.text_secondary)
                    .child(labels.feed_gap())
            }))
            .child(
                div()
                    .id("paseo-notices-list")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .children(empty)
                    .children(
                        (!self.rows.is_empty()).then(|| settings::card(&tokens).children(rows)),
                    ),
            )
            .into_any_element()
    }
}

fn title<'a>(notice: &'a Attention, words: &'static Translator) -> &'a str {
    let fallback = match notice.kind {
        AttentionKind::AgentFinished => words.notifications().session_finished(),
        AttentionKind::AgentPermission => words.notifications().session_needs_input(),
        AttentionKind::AgentError => words.paseo_notices().agent_error(),
        AttentionKind::TerminalFinished => words.notifications().terminal_finished(),
        AttentionKind::TerminalInput => words.notifications().terminal_needs_input(),
        AttentionKind::Plugin => words.paseo_notices().plugin_alert(),
    };
    notice
        .title
        .as_deref()
        .filter(|title| !title.is_empty())
        .unwrap_or(fallback)
}
