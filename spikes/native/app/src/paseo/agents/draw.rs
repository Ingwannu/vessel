use gpui::{AnyElement, App, Context, Div, Render, Window, div, prelude::*, px};
use vessel_app_kit::{
    ButtonKind, ButtonState, ControlSizing, Tokens, Type, TypeExt as _, button_with_kind_at,
    chat_markdown,
    theme::{
        radius::{R2, R5},
        spacing::{S0, S1, S1_5, S2, S3, S4},
    },
    tokens,
};
use vessel_app_link::paseo::agents::{Agent, Entry, Item, Status};

use super::{AgentPane, matches_workspace, selected_agent};

// Leave a readable measure on wide desktops and allow the column to shrink on phones.
// Shorter user bubbles keep an inset on the opposite side of the conversation.
const USER_BUBBLE_WIDTH: f32 = 688.0;

impl Render for AgentPane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let theme = tokens(cx);
        let sizing = ControlSizing::from_compact(vessel_app_kit::breakpoint::phone(window));
        let page = div()
            .id("paseo-agents")
            .size_full()
            .flex()
            .flex_col()
            .min_h(px(S0))
            .min_w(px(S0));
        if self.selection.workspace_id.is_none() {
            return page.child(status_line("Open a workspace to see its agents.", &theme));
        }
        let current = self.current_generation();
        let loading = self
            .generation
            .is_none_or(|generation| Some(generation) != current);
        let active = selected_agent(&self.selection).is_some();
        let page = page.child(self.directory(loading, sizing, &theme, cx));
        if !active {
            return page;
        }
        let content = self.conversation(&theme, sizing, cx);
        page.child(content)
            .children(self.selected_composer(window, cx))
    }
}

impl AgentPane {
    fn directory(
        &self,
        loading: bool,
        sizing: ControlSizing,
        theme: &Tokens,
        cx: &mut Context<'_, Self>,
    ) -> Div {
        let mut agents: Vec<&Agent> = self
            .agents
            .values()
            .filter(|agent| matches_workspace(agent, &self.selection))
            .collect();
        agents.sort_unstable_by(|left, right| {
            right
                .updated_at
                .cmp(&left.updated_at)
                .then_with(|| left.id.cmp(&right.id))
        });
        let list = div()
            .flex_none()
            .w_full()
            .min_w(px(S0))
            .border_b_1()
            .border_color(theme.border_faint);
        let hint = match (loading, agents.is_empty(), selected_agent(&self.selection)) {
            (true, _, _) => Some("Waiting for the host…"),
            (false, true, None) => Some("No agents in this workspace."),
            (false, false, None) => Some("Choose an agent to open its conversation."),
            _ => None,
        };
        list.children(hint.map(|hint| status_line(hint, theme)))
            .child(
                div()
                    .id("paseo-agent-list")
                    .w_full()
                    .min_w(px(S0))
                    .overflow_x_scroll()
                    .flex()
                    .items_center()
                    .gap(px(S1))
                    .p(px(S2))
                    .children(agents.into_iter().map(|agent| {
                        let active = selected_agent(&self.selection) == Some(agent.id.as_str());
                        let id = agent.id.clone();
                        let label = agent
                            .title
                            .as_deref()
                            .filter(|title| !title.is_empty())
                            .unwrap_or(&agent.provider);
                        let label = if active {
                            format!("{label} · {}", lifecycle(agent.status))
                        } else {
                            label.to_owned()
                        };
                        button_with_kind_at(
                            format!("paseo-agent:{id}"),
                            label,
                            if active {
                                ButtonKind::Secondary
                            } else {
                                ButtonKind::Ghost
                            },
                            ButtonState::Enabled,
                            sizing,
                            theme,
                        )
                        .flex_none()
                        .focusable()
                        .tab_stop(true)
                        .on_click(
                            cx.listener(move |pane, _, _, cx| pane.choose(Some(id.clone()), cx)),
                        )
                    })),
            )
    }

    fn conversation(
        &self,
        theme: &Tokens,
        sizing: ControlSizing,
        cx: &mut Context<'_, Self>,
    ) -> Div {
        let column = div().flex_1().min_h(px(S0)).min_w(px(S0)).flex().flex_col();
        let column = column.child(self.conversation_actions(theme, sizing, cx));
        let Some(history) = &self.timeline else {
            return if self.timeline_error {
                column
            } else {
                column.child(status_line("Loading conversation…", theme))
            };
        };
        if history.rows.is_empty() {
            return column.child(status_line("No messages yet.", theme));
        }
        let rows = history.rows.clone();
        let agent = selected_agent(&self.selection).unwrap_or_default();
        let timeline_id = format!("paseo-chat:{agent}:{}", history.epoch);
        let theme = *theme;
        let width = self.geometry.width;
        column.child(
            div()
                .id("paseo-conversation-history")
                .flex_1()
                .min_h(px(S0))
                .min_w(px(S0))
                .child(self.list.element(move |index, window, cx| {
                    rows.get(index).map_or_else(
                        || div().into_any_element(),
                        |entry| timeline_row(entry, &timeline_id, &theme, width, window, cx),
                    )
                })),
        )
    }

    fn conversation_actions(
        &self,
        theme: &Tokens,
        sizing: ControlSizing,
        cx: &mut Context<'_, Self>,
    ) -> Div {
        let mut actions = div()
            .flex_none()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(S1))
            .px(px(S3));
        if self
            .timeline
            .as_ref()
            .is_some_and(|history| history.has_older)
        {
            actions = actions.child(
                button_with_kind_at(
                    "paseo-conversation-older",
                    if self.older_pending {
                        "Loading earlier messages…"
                    } else {
                        "Load earlier messages"
                    },
                    ButtonKind::Ghost,
                    if self.older_pending {
                        ButtonState::Disabled
                    } else {
                        ButtonState::Enabled
                    },
                    sizing,
                    theme,
                )
                .when(!self.older_pending, |button| {
                    button
                        .focusable()
                        .tab_stop(true)
                        .on_click(cx.listener(|pane, _, _, cx| pane.read_older(cx)))
                }),
            );
        }
        if self
            .timeline
            .as_ref()
            .is_some_and(|history| !history.rows.is_empty())
        {
            actions = actions.child(
                button_with_kind_at(
                    "paseo-conversation-latest",
                    "Latest",
                    ButtonKind::Ghost,
                    ButtonState::Enabled,
                    sizing,
                    theme,
                )
                .focusable()
                .tab_stop(true)
                .on_click(cx.listener(|pane, _, _, cx| {
                    pane.list.to_end();
                    cx.notify();
                })),
            );
        }
        if self.timeline_error {
            actions = actions
                .child(status_line("Conversation history is unavailable.", theme))
                .child(
                    button_with_kind_at(
                        "paseo-conversation-retry",
                        "Retry",
                        ButtonKind::Ghost,
                        ButtonState::Enabled,
                        sizing,
                        theme,
                    )
                    .focusable()
                    .tab_stop(true)
                    .on_click(cx.listener(|pane, _, _, cx| pane.retry_history(cx))),
                );
        }
        actions
    }
}

fn status_line(text: &'static str, theme: &Tokens) -> Div {
    div()
        .py(px(S2))
        .px(px(S3))
        .face(Type::Body)
        .text_color(theme.text_secondary)
        .child(text)
}

fn lifecycle(status: Status) -> &'static str {
    match status {
        Status::Initializing => "Starting",
        Status::Idle => "Idle",
        Status::Running => "Running",
        Status::Error => "Error",
        Status::Closed => "Closed",
        Status::Unknown => "Status unavailable",
    }
}

fn timeline_row(
    entry: &Entry,
    timeline_id: &str,
    theme: &Tokens,
    width: Option<u16>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let label = |label: String| {
        div()
            .face(Type::Body)
            .text_color(theme.text_secondary)
            .child(label)
    };
    let draft = div()
        .w_full()
        .min_w(px(S0))
        .when_some(width, |column, points| {
            column.max_w(px(f32::from(points))).mx_auto()
        })
        .px(px(S4))
        .py(px(S1_5));
    let message = match &entry.item {
        Item::UserMessage { text } => div()
            .flex()
            .justify_end()
            .child(
                div()
                    .max_w(px(USER_BUBBLE_WIDTH))
                    .rounded(px(R5))
                    .bg(theme.bg_active)
                    .py(px(S2))
                    .px(px(S3))
                    .child(text.clone()),
            )
            .into_any_element(),
        Item::AssistantMessage { text } => chat_markdown(
            format!("{timeline_id}:{}", entry.seq_start),
            text,
            entry.seq_end,
            None,
            theme,
            window,
            cx,
        ),
        Item::Reasoning { text } => label(text.clone()).into_any_element(),
        Item::ToolCall {
            name,
            status,
            detail,
        } => {
            let summary = detail
                .command
                .as_deref()
                .or(detail.file_path.as_deref())
                .or(detail.query.as_deref())
                .or(detail.url.as_deref())
                .or(detail.label.as_deref())
                .or(detail.description.as_deref());
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(S1))
                .rounded(px(R2))
                .bg(theme.bg_well)
                .p(px(S2))
                .child(label(format!("{name} · {status}")))
                .children(summary.map(|summary| div().child(summary.to_owned())))
                .into_any_element()
        }
        Item::Todo { items } => div()
            .flex()
            .flex_col()
            .gap(px(S1))
            .children(items.iter().map(|item| {
                let mark = if item.completed { "✓" } else { "○" };
                label(format!("{mark} {}", item.text))
            }))
            .into_any_element(),
        Item::Error { message } => label(message.clone())
            .text_color(theme.danger)
            .into_any_element(),
        Item::Notification { level, message } => {
            label(format!("{level} · {message}")).into_any_element()
        }
        Item::Compaction { status } => {
            label(format!("Context compaction · {status}")).into_any_element()
        }
        Item::Plugin { plugin_id, kind } => {
            label(format!("{plugin_id} · {kind}")).into_any_element()
        }
        Item::Unknown => label("Timeline item unavailable".to_owned()).into_any_element(),
    };
    draft.child(message).into_any_element()
}
