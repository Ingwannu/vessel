//! A per-host desktop activity list. Keep its cursor alive across tab changes
//! and its history in memory because the daemon does not offer notice replay.

use std::{
    collections::{BTreeSet, VecDeque},
    time::Duration,
};

use crate::paseo::settings::local_preferences;
use gpui::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    StatefulInteractiveElement as _, Styled as _, Subscription, Task, WeakEntity, Window, div, px,
};
use tokio::sync::watch;
use vessel_app_kit::{Type, TypeExt, outline_button, settings, theme::spacing};
use vessel_app_link::paseo::{
    notices::{
        Attention, AttentionKind, Claims, Delivery, Feed, NoticeTopics, NoticesError, Presence,
        Visibility, presence,
    },
    transport::{PaseoConnection, PaseoGeneration},
};
use vessel_app_view::{localization::Translator, prefs::NoticePlugin};

use super::{PageContext, body, delivery_settings, desktop, words};

const MAX_NOTICES: usize = 80;
const MAX_PLUGINS: usize = 32;
const HEARTBEAT: Duration = Duration::from_secs(15);

pub(super) struct Page {
    context: PageContext,
    words: Option<&'static Translator>,
    state: State,
    rows: VecDeque<Attention>,
    missed: bool,
    listener: Task<()>,
    claims: watch::Sender<Claims>,
    presence: watch::Sender<Presence>,
    plugins: BTreeSet<NoticePlugin>,
    _settings: Subscription,
    _focused: Subscription,
    _activation: Subscription,
    _keys: Subscription,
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
    pub(super) fn new(page: &PageContext, window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        let (claims, claim_updates) =
            watch::channel(delivery_settings::claims(NoticeTopics::CoreAndPlugins, cx));
        let (presence, presence_updates) = watch::channel(Presence {
            visibility: visibility(window),
            focused_agent: desktop::focused(cx).cloned(),
            last_activity: chrono::Utc::now(),
        });
        let settings = cx.observe_global::<local_preferences::LocalPreferences>(|view, cx| {
            let eligible = delivery_settings::claims(NoticeTopics::CoreAndPlugins, cx);
            let _changed = view.claims.send_if_modified(|old| {
                if *old == eligible {
                    return false;
                }
                *old = eligible;
                true
            });
            desktop::reconcile(cx);
            cx.notify();
        });
        let focused = cx.observe_global::<desktop::Desktop>(|view, cx| {
            let focused = desktop::focused(cx);
            let _changed = view.presence.send_if_modified(|snapshot| {
                if snapshot.focused_agent.as_ref() == focused {
                    return false;
                }
                snapshot.focused_agent = focused.cloned();
                snapshot.last_activity = chrono::Utc::now();
                true
            });
        });
        let activation = cx.observe_window_activation(window, |view, window, _cx| {
            let visibility = visibility(window);
            let _changed = view.presence.send_if_modified(|snapshot| {
                if snapshot.visibility == visibility {
                    return false;
                }
                snapshot.visibility = visibility;
                if visibility == Visibility::Active {
                    snapshot.last_activity = chrono::Utc::now();
                }
                true
            });
        });
        let keys = cx.observe_keystrokes(|view, _, window, _cx| {
            if window.is_window_active() {
                let at = chrono::Utc::now();
                let _changed = view.presence.send_if_modified(|snapshot| {
                    if at.signed_duration_since(snapshot.last_activity)
                        < chrono::TimeDelta::seconds(5)
                    {
                        return false;
                    }
                    snapshot.last_activity = at;
                    true
                });
            }
        });
        Self {
            context: page.clone(),
            words: words(),
            state: State::Connecting,
            rows: VecDeque::new(),
            missed: false,
            listener: start(page, claim_updates, presence_updates, cx),
            claims,
            presence,
            plugins: BTreeSet::new(),
            _settings: settings,
            _focused: focused,
            _activation: activation,
            _keys: keys,
        }
    }

    pub(super) fn runtime(&self) -> &tokio::runtime::Handle {
        &self.context.runtime
    }

    pub(super) fn plugins(&self) -> impl Iterator<Item = &NoticePlugin> {
        self.plugins.iter()
    }

    fn transition(&mut self, state: State, cx: &mut Context<'_, Self>) {
        if matches!(self.state, State::Listening) && !matches!(state, State::Listening) {
            self.missed = true;
        }
        self.state = state;
        cx.notify();
    }

    fn record(
        &mut self,
        host: &str,
        generation: PaseoGeneration,
        notice: Attention,
        cx: &mut Context<'_, Self>,
    ) {
        if !matches!(&*self.context.client.connection().borrow(),
            PaseoConnection::Connected { generation: current, server }
                if *current == generation && server.server_id == host)
        {
            return;
        }
        if let Some(writing) = local_preferences::words(cx).or(self.words) {
            let heading = title(&notice, writing);
            let snapshot = self.presence.borrow().clone();
            desktop::deliver(cx, host, &notice, heading, &snapshot);
        }
        if self.plugins.len() < MAX_PLUGINS
            && let Some(plugin) = &notice.plugin
        {
            let _added = self.plugins.insert(plugin.clone());
        }
        if self.rows.len() == MAX_NOTICES {
            let _expired = self.rows.pop_back();
        }
        self.rows.push_front(notice);
        cx.notify();
    }

    fn retry(&mut self, cx: &mut Context<'_, Self>) {
        if matches!(self.state, State::Unavailable) {
            self.transition(State::Subscribing, cx);
            self.listener = start(
                &self.context,
                self.claims.subscribe(),
                self.presence.subscribe(),
                cx,
            );
        }
    }
}

fn visibility(window: &Window) -> Visibility {
    if window.is_window_active() {
        Visibility::Active
    } else {
        Visibility::Background
    }
}

fn start(
    page: &PageContext,
    mut claims: watch::Receiver<Claims>,
    mut presence_updates: watch::Receiver<Presence>,
    cx: &mut Context<'_, Page>,
) -> Task<()> {
    let page = page.clone();
    cx.spawn(async move |entity, cx| {
        let mut connection = page.client.connection();
        loop {
            let state = connection.borrow_and_update().clone();
            let eligible = *claims.borrow_and_update();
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
                let mut eligible = eligible;
                if matches!(topics, NoticeTopics::Core) {
                    eligible.plugins = Delivery::Passive;
                }
                let snapshot = presence_updates.borrow_and_update().clone();
                if eligible.participates() {
                    let _sent = presence(&page.client, generation, &snapshot).await;
                }
                let start = page.runtime.spawn(Feed::open(
                    page.client.clone(),
                    page.runtime.clone(),
                    generation,
                    topics,
                    eligible,
                ));
                let feed = tokio::select! {
                    result = start => result.ok().and_then(Result::ok),
                    changed = connection.changed() => {
                        if changed.is_err() { break; }
                        continue;
                    }
                };
                if let Some(feed) = feed {
                    let live = Live {
                        page: &page,
                        host: &server.server_id,
                        generation,
                        eligible,
                    };
                    if !live
                        .listen(
                            feed,
                            &mut connection,
                            &mut claims,
                            &mut presence_updates,
                            &entity,
                            cx,
                        )
                        .await
                    {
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
            tokio::select! {
                result = connection.changed() => if result.is_err() { break; },
                result = claims.changed() => if result.is_err() { break; },
            }
        }
    })
}

struct Live<'a> {
    page: &'a PageContext,
    host: &'a str,
    generation: PaseoGeneration,
    eligible: Claims,
}

impl Live<'_> {
    async fn listen(
        &self,
        mut feed: Feed,
        connection: &mut watch::Receiver<PaseoConnection>,
        claims: &mut watch::Receiver<Claims>,
        presence_updates: &mut watch::Receiver<Presence>,
        entity: &WeakEntity<Page>,
        cx: &mut gpui::AsyncApp,
    ) -> bool {
        if entity
            .update(cx, |view, cx| view.transition(State::Listening, cx))
            .is_err()
        {
            return false;
        }
        let timer = cx.background_executor().timer(HEARTBEAT);
        tokio::pin!(timer);
        loop {
            tokio::select! {
                biased;
                changed = connection.changed() => return changed.is_ok(),
                changed = claims.changed() => {
                    feed.release().await;
                    return changed.is_ok();
                }
                changed = presence_updates.changed(), if self.eligible.participates() => {
                    if changed.is_err() { return false; }
                    self.send_presence(presence_updates).await;
                }
                () = &mut timer, if self.eligible.participates() => {
                    self.send_presence(presence_updates).await;
                    timer.set(cx.background_executor().timer(HEARTBEAT));
                }
                event = feed.next_event() => {
                    let updated = match event {
                        Ok(attention) => entity.update(cx, |view, cx| view.record(self.host, self.generation, attention, cx)),
                        Err(NoticesError::FeedLagged | NoticesError::Wire(_)) =>
                            entity.update(cx, |view, cx| { view.missed = true; cx.notify(); }),
                        Err(_closed) => {
                            let _offline = entity.update(cx, |view, cx| view.transition(State::Offline, cx));
                            return false;
                        }
                    };
                    if updated.is_err() { return false; }
                }
            }
        }
    }

    async fn send_presence(&self, updates: &mut watch::Receiver<Presence>) {
        let snapshot = updates.borrow_and_update().clone();
        let _sent = presence(&self.page.client, self.generation, &snapshot).await;
    }
}

impl Render for Page {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let Some(words) = local_preferences::words(cx).or(self.words) else {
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
        let controls = delivery_settings::render(self, words, &tokens, cx);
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
                    .children(controls)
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
