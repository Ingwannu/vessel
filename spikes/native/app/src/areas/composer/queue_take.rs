//! A guarded removal transfers the waiting prompt to its own session draft.
//! The typed nontext blocks still travel with that prompt on its next send.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use vessel_app_kit::Tokens;
use vessel_app_kit::assets::Glyph;
use vessel_app_kit::attachment::{
    Body, ScopedPillClick, Standing, attachment_pill_scoped, attachment_tray,
};
use vessel_app_kit::ui::{AnyElement, Context, IntoElement as _, ParentElement as _, Window};
use vessel_app_link::{Act, ActAnswer, ActKind, Command};
use vessel_app_view::Lang;
use vessel_app_view::composer::drafts::{DraftKey, Drafts};
use vessel_app_view::machine_book::Name;
use vessel_proto::conversation::serves_guarded_queue_remove;
use vessel_proto::{ContentBlock, PromptQueue, QueuedPrompt, SessionId};

use crate::shell::Shell;

struct Pending {
    machine: String,
    prompt: QueuedPrompt,
}

// Each source is already bounded before it can be persisted or queued.
const MERGED_DRAFT_LIMIT: usize = Drafts::MAX_TEXT
    .saturating_add(PromptQueue::MAX_BYTES)
    .saturating_add(2);

#[derive(Default)]
pub(super) struct QueueTakes {
    pending: HashMap<SessionId, Pending>,
    carried: HashMap<SessionId, Vec<Arc<ContentBlock>>>,
    large_drafts: HashMap<SessionId, String>,
}

impl std::fmt::Debug for QueueTakes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // All three maps retain user content, including attachment metadata.
        f.debug_struct("QueueTakes").finish_non_exhaustive()
    }
}

pub(in crate::areas) fn split(content: &[ContentBlock]) -> (String, Vec<ContentBlock>) {
    let mut text = String::new();
    let mut blocks = Vec::new();
    for block in content {
        match block {
            ContentBlock::Text { text: part } => text.push_str(part),
            ContentBlock::ResourceLink { .. }
            | ContentBlock::Opaque { .. }
            | ContentBlock::Attachment { .. }
            | ContentBlock::Context(_)
            | ContentBlock::Review(_) => blocks.push(block.clone()),
        }
    }
    (text, blocks)
}

fn merge_text(mut prior: String, taken: &str) -> String {
    if !prior.is_empty() && !taken.is_empty() {
        prior.push_str("\n\n");
    }
    prior.push_str(taken);
    prior
}

impl Shell {
    /// Whether the click was consumed here instead of opening the old editor.
    pub(crate) fn start_queue_take(
        &mut self,
        machine: String,
        session: SessionId,
        prompt: &QueuedPrompt,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> bool {
        let target = DraftKey::Session { session };
        if self
            .areas
            .composer
            .queue_takes
            .pending
            .contains_key(&session)
        {
            return true;
        }
        let enabled = self
            .fleet
            .machines
            .iter()
            .find(|known| known.name == machine)
            .and_then(|known| known.protocol)
            .is_some_and(serves_guarded_queue_remove);
        let held = &self.areas.composer.queue_takes;
        let large_only = held
            .large_drafts
            .keys()
            .filter(|session| !held.carried.contains_key(*session))
            .count();
        if !enabled
            || self.composer_destination() != Some(target)
            || self.composer_draft_has_payload(target, cx)
            || self.has_queue_take_blocks(session)
            || held.large_drafts.contains_key(&session)
            || held
                .pending
                .len()
                .saturating_add(held.carried.len())
                .saturating_add(large_only)
                >= vessel_app_view::composer::trays::Trays::MAX
        {
            return false;
        }
        let Some(connection) = Name::parse(&machine)
            .ok()
            .and_then(|name| self.attachment_context(&name))
        else {
            return false;
        };
        if self.areas.session.open.as_ref().is_some_and(|open| {
            open.session != session
                || open.machine != machine
                || open
                    .binding
                    .as_ref()
                    .is_some_and(|binding| binding.address.node != connection.node())
        }) {
            return false;
        }
        let act = Act::QueueTake {
            connection,
            entry: prompt.id,
            revision: prompt.revision,
        };
        let pending = Pending {
            machine: machine.clone(),
            prompt: prompt.clone(),
        };
        drop(
            self.areas
                .composer
                .queue_takes
                .pending
                .insert(session, pending),
        );
        self.command(Command::Act {
            machine,
            session,
            act,
        });
        self.areas.session.composer.focus(window, cx);
        cx.notify();
        true
    }

    pub(crate) fn queue_take_answered(&mut self, answer: &ActAnswer, cx: &mut Context<'_, Self>) {
        let session = answer.session;
        let state = &mut self.areas.composer.queue_takes;
        if answer.kind != ActKind::QueueTake
            || state
                .pending
                .get(&session)
                .is_none_or(|pending| pending.machine != answer.machine)
        {
            return;
        }
        let Some(pending) = state.pending.remove(&session) else {
            return;
        };
        if let Err(problem) = &answer.result {
            if problem.code.is_some() {
                return;
            }
            // A lost reply can follow a committed removal. Keep a recoverable
            // copy and let the person check the queue before sending it.
            let line = match self.t.lang {
                Lang::En => {
                    "Removal was not confirmed. Check the queue before sending the recovered draft."
                }
                Lang::Ko => {
                    "제거를 확인하지 못했습니다. 복구된 초안을 보내기 전에 대기열을 확인하세요."
                }
            };
            self.notice = Some(line.to_owned());
        }
        let (taken, blocks) = split(&pending.prompt.content);
        if !blocks.is_empty() {
            drop(
                state
                    .carried
                    .insert(session, blocks.into_iter().map(Arc::new).collect()),
            );
        }
        let visible = self
            .areas
            .session
            .open
            .as_ref()
            .is_some_and(|open| open.session == session && open.machine == answer.machine);
        let key = DraftKey::Session { session };
        let prior = if visible {
            self.areas
                .session
                .restore
                .borrow()
                .clone()
                .unwrap_or_else(|| self.areas.session.composer.text(cx))
        } else {
            self.queue_session_draft(session).to_owned()
        };
        let text = merge_text(prior, &taken);
        if text.len() > Drafts::MAX_TEXT {
            // The device draft limit is smaller than a valid queued prompt
            // merged with a valid draft. Persist the taken text first so
            // closing the app still recovers it, and retain the combination
            // during navigation. Pre-existing oversized input is only live.
            self.keep_draft(key, &taken, cx);
            let retained = if text.len() <= MERGED_DRAFT_LIMIT {
                &text
            } else {
                &taken
            };
            let _old = self
                .areas
                .composer
                .queue_takes
                .large_drafts
                .insert(session, retained.as_str().to_owned());
        } else {
            self.keep_draft(key, &text, cx);
        }
        if visible {
            *self.areas.session.restore.borrow_mut() = Some(text);
        }
    }

    pub(super) fn queue_session_draft(&self, session: SessionId) -> &str {
        self.areas
            .composer
            .queue_takes
            .large_drafts
            .get(&session)
            .map_or_else(
                || {
                    self.areas
                        .composer
                        .drafts
                        .text(DraftKey::Session { session })
                },
                String::as_str,
            )
    }

    pub(super) fn keep_queue_session_draft(
        &mut self,
        session: SessionId,
        text: &str,
        cx: &mut Context<'_, Self>,
    ) {
        let drafts = &mut self.areas.composer.queue_takes.large_drafts;
        if text.len() > Drafts::MAX_TEXT
            && let Some(retained) = drafts.get_mut(&session)
        {
            if text.len() <= MERGED_DRAFT_LIMIT {
                text.clone_into(retained);
            }
            return;
        }
        let _old = drafts.remove(&session);
        self.keep_draft(DraftKey::Session { session }, text, cx);
    }

    pub(crate) fn queue_take_waiting(&self, session: SessionId) -> bool {
        self.areas
            .composer
            .queue_takes
            .pending
            .contains_key(&session)
            || self
                .areas
                .session
                .open
                .as_ref()
                .is_some_and(|open| open.session == session)
                && self.areas.session.restore.borrow().is_some()
    }

    pub(super) fn has_queue_take_blocks(&self, session: SessionId) -> bool {
        self.areas
            .composer
            .queue_takes
            .carried
            .contains_key(&session)
    }

    pub(super) fn queue_take_blocks(&self, session: SessionId) -> Vec<ContentBlock> {
        self.areas
            .composer
            .queue_takes
            .carried
            .get(&session)
            .into_iter()
            .flatten()
            .map(|item| item.as_ref().clone())
            .collect()
    }

    pub(super) fn finish_queue_take_send(&mut self, session: SessionId, sent: &[ContentBlock]) {
        if !sent.is_empty() {
            drop(self.areas.composer.queue_takes.carried.remove(&session));
        }
    }
}

fn block_name(block: &ContentBlock, lang: Lang) -> String {
    match (block, lang) {
        (ContentBlock::Attachment { attachment }, _) => attachment.name.as_str().to_owned(),
        (ContentBlock::ResourceLink { name, .. }, _) => name.clone(),
        (ContentBlock::Context(context), _) => context.title.as_str().to_owned(),
        (ContentBlock::Review(_), Lang::En) => "Review feedback".to_owned(),
        (ContentBlock::Review(_), Lang::Ko) => "리뷰 피드백".to_owned(),
        (_, Lang::En) => "Queued content".to_owned(),
        (_, Lang::Ko) => "대기열 콘텐츠".to_owned(),
    }
}

pub(super) fn pills(
    shell: &Shell,
    tokens: &Tokens,
    touch: bool,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    let session = shell.areas.session.open.as_ref()?.session;
    let blocks = shell.areas.composer.queue_takes.carried.get(&session)?;
    let pills = blocks.iter().enumerate().map(|(index, block)| {
        let body = Body::Label {
            icon: Glyph::FileText,
            title: block_name(block, shell.t.lang).into(),
            subtitle: shell.words.composer().file().into(),
        };
        let identity = Arc::clone(block);
        let remove: ScopedPillClick<Shell> = Rc::new(move |shell, _index, _window, cx| {
            if shell.areas.composer.sends.contains_key(&session) {
                return;
            }
            let carrying = &mut shell.areas.composer.queue_takes.carried;
            if let Some(blocks) = carrying.get_mut(&session) {
                blocks.retain(|block| !Arc::ptr_eq(block, &identity));
                if blocks.is_empty() {
                    drop(carrying.remove(&session));
                }
            }
            cx.notify();
        });
        attachment_pill_scoped(
            "queue-take-content",
            index,
            &body,
            Standing::Quiet,
            None,
            remove,
            touch,
            tokens,
            cx,
        )
    });
    Some(attachment_tray().children(pills).into_any_element())
}

#[cfg(test)]
mod tests;
