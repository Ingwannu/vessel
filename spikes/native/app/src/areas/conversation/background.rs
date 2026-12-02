//! The chat's monitor list owns no agent state. It refreshes only while
//! open and only the selected connection may answer its pending request.

use std::time::Duration;

use vessel_app_kit::theme::spacing;
use vessel_app_kit::ui::{
    AnyElement, Context, IntoElement as _, ParentElement as _, StatefulInteractiveElement as _,
    Styled as _, div, px,
};
use vessel_app_kit::{ButtonKind, ButtonState, Tokens, Type, TypeExt as _, button_with_kind};
use vessel_app_link::workspace::{Ask, background};
use vessel_app_view::connection::ConnectionContext;
use vessel_proto::forge::{BackgroundMonitor, CHANGE_REQUEST_WATCH_PROTOCOL};
use vessel_proto::{ChangeWatchId, SessionId, SessionMode};

use crate::shell::Shell;

const REFRESH: Duration = Duration::from_secs(5);
type Chat = (ConnectionContext, SessionId);

#[derive(Default)]
pub(super) struct Panel {
    opened: Option<Chat>,
    sequence: background::RequestId,
    pending: Option<background::Ask>,
    monitors: Vec<BackgroundMonitor>,
    failed: bool,
}

impl Panel {
    pub(super) fn clear(&mut self) {
        self.opened = None;
        self.pending = None;
        self.monitors.clear();
        self.failed = false;
    }

    fn settle(&mut self, current: Option<&Chat>, answer: background::Answer) -> bool {
        if self.pending.as_ref() != Some(&answer.ask)
            || self.opened.as_ref() != current
            || current.is_none()
        {
            return false;
        }
        self.pending = None;
        match answer.result {
            Ok(work) => {
                self.monitors = work.monitors;
                self.failed = false;
            }
            Err(_) => self.failed = true,
        }
        true
    }
}

fn selected(shell: &Shell) -> Option<Chat> {
    let needed = CHANGE_REQUEST_WATCH_PROTOCOL?;
    let area = &shell.areas.conversation;
    let shown = area.shown.as_ref()?;
    let info = area.info.as_ref()?;
    if info.id != shown.session
        || info.marks.archived_at.is_some()
        || !matches!(info.spec.mode, SessionMode::Structured { .. })
    {
        return None;
    }
    let machine = shell
        .fleet
        .online()
        .find(|machine| machine.name == shown.machine)?;
    if machine.protocol? < needed {
        return None;
    }
    Some((machine.connection_context()?, shown.session))
}

impl Shell {
    fn toggle_background_work(&mut self, cx: &mut Context<'_, Self>) {
        let Some(chat) = selected(self) else {
            return;
        };
        let panel = &mut self.areas.conversation.background;
        let was_open = panel.opened.as_ref() == Some(&chat);
        panel.clear();
        if !was_open {
            panel.opened = Some(chat);
            self.request_background_work(None, cx);
        }
        cx.notify();
    }

    fn request_background_work(&mut self, stop: Option<ChangeWatchId>, cx: &mut Context<'_, Self>) {
        let Some(chat) = selected(self) else {
            return;
        };
        let panel = &mut self.areas.conversation.background;
        if panel.opened.as_ref() != Some(&chat)
            || panel.pending.is_some()
            || stop
                .is_some_and(|watch| !panel.monitors.iter().any(|monitor| monitor.watch == watch))
        {
            return;
        }
        let Some(id) = panel.sequence.next() else {
            return;
        };
        panel.sequence = id;
        let (context, session) = chat;
        let machine = context.machine().as_str().to_owned();
        let ask = background::Ask {
            context,
            session,
            id,
            stop,
        };
        panel.pending = Some(ask.clone());
        self.ask(&machine, Ask::Background(ask));
        cx.notify();
    }

    pub(crate) fn background_work_answered(
        &mut self,
        answer: background::Answer,
        cx: &mut Context<'_, Self>,
    ) -> bool {
        let current = selected(self);
        let panel = &mut self.areas.conversation.background;
        let id = answer.ask.id;
        if !panel.settle(current.as_ref(), answer) {
            return false;
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(REFRESH).await;
            let _gone = this.update(cx, |shell, cx| {
                if shell.areas.conversation.background.sequence == id {
                    shell.request_background_work(None, cx);
                }
            });
        })
        .detach();
        true
    }
}

pub(super) fn controls(
    shell: &Shell,
    tokens: &Tokens,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    let current = selected(shell)?;
    let panel = &shell.areas.conversation.background;
    let opened = panel.opened.as_ref() == Some(&current);
    let words = shell.words.chat_background();
    let mut control = div().flex().flex_col().gap(px(spacing::S1)).child(
        button_with_kind(
            "chat-background-work",
            words.label(),
            ButtonKind::Secondary,
            ButtonState::Enabled,
            tokens,
        )
        .on_click(cx.listener(|shell, _event, _window, cx| shell.toggle_background_work(cx))),
    );
    if opened {
        control = control.child(rows(shell, tokens, cx));
    }
    Some(control.into_any_element())
}

fn rows(shell: &Shell, tokens: &Tokens, cx: &mut Context<'_, Shell>) -> AnyElement {
    let words = shell.words.chat_background();
    let panel = &shell.areas.conversation.background;
    let waiting = panel.pending.is_some();
    let status = if panel.failed {
        Some(words.unavailable())
    } else if panel.monitors.is_empty() {
        Some(if waiting {
            words.loading()
        } else {
            words.empty()
        })
    } else {
        None
    };
    div()
        .flex()
        .flex_col()
        .children(status.map(|status| div().type_(Type::Meta).child(status)))
        .children(panel.monitors.iter().map(|monitor| {
            let watch = monitor.watch;
            let stop = button_with_kind(
                format!("chat-background-stop-{watch}"),
                words.stop(),
                ButtonKind::Secondary,
                if waiting {
                    ButtonState::Disabled
                } else {
                    ButtonState::Enabled
                },
                tokens,
            );
            let stop = if waiting {
                stop
            } else {
                stop.on_click(cx.listener(move |shell, _event, _window, cx| {
                    shell.request_background_work(Some(watch), cx);
                }))
            };
            div()
                .flex()
                .items_center()
                .gap(px(spacing::S2))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(spacing::S0))
                        .truncate()
                        .type_(Type::Meta)
                        .child(monitor.url.to_string()),
                )
                .children(
                    monitor
                        .stale
                        .then(|| div().type_(Type::Meta).child(words.stale())),
                )
                .child(stop)
        }))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use vessel_app_view::connection::{ConnectionEpochs, MachineKey};
    use vessel_proto::{NodeId, forge::BackgroundWork};

    use super::*;

    #[test]
    fn a_late_monitor_list_cannot_replace_a_reconnected_chats_list() {
        let mut epochs = ConnectionEpochs::default();
        let alias = MachineKey::from_book("host");
        let node = NodeId::random();
        let session = SessionId::random();
        let old = epochs.admit(alias.clone(), node).unwrap();
        let new = epochs.admit(alias, node).unwrap();
        let old_id = background::RequestId::default().next().unwrap();
        let earlier = background::Ask {
            context: old,
            session,
            id: old_id,
            stop: None,
        };
        let current = background::Ask {
            context: new.clone(),
            session,
            id: old_id.next().unwrap(),
            stop: None,
        };
        let selected = (new, session);
        let monitor = BackgroundMonitor {
            watch: ChangeWatchId::random(),
            url: "https://github.com/owner/repo/pull/7".parse().unwrap(),
            started_at: chrono::DateTime::UNIX_EPOCH,
            stale: false,
        };
        let mut panel = Panel {
            opened: Some(selected.clone()),
            sequence: current.id,
            pending: Some(current.clone()),
            ..Panel::default()
        };
        assert!(!panel.settle(
            Some(&selected),
            background::Answer {
                ask: earlier,
                result: Ok(BackgroundWork {
                    monitors: Vec::new()
                }),
            }
        ));
        assert!(panel.settle(
            Some(&selected),
            background::Answer {
                ask: current,
                result: Ok(BackgroundWork {
                    monitors: vec![monitor.clone()]
                }),
            }
        ));
        assert_eq!(panel.monitors, [monitor]);
    }
}
