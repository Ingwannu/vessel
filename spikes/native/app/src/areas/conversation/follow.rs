//! What the shell tells the conversation: a session opened, Settings'
//! display, the session's records, an act's answer, a lost connection, a
//! record to bring into view, a disclosure turned, and the machine book's
//! renames and forgets.

use vessel_app_kit::{Reveal, ui::Context};
use vessel_app_link::sessions::{Access, Read};
use vessel_app_link::{Act, ActAnswer, ActKind, Acted, Command};
use vessel_app_view::Card;
use vessel_app_view::prefs::ConversationDisplay;
use vessel_app_view::session::is_live;
use vessel_proto::{EventRecord, EventSeq, SessionId};

use super::area::{Followup, display_mode};
use super::{ConversationArea, Seat};
use crate::areas::session::Open;
use crate::shell::Shell;

impl Shell {
    /// Read only the projections the presentation supports, retaining the
    /// authenticated owner for metadata hydration after a resolved open.
    pub(crate) fn conversation_opened(&mut self, open: &Open, cx: &mut Context<'_, Self>) {
        self.hear_find(cx);
        self.areas.conversation.open(&open.machine, open.session);
        self.origin_read();
        for (act, read) in [
            (Act::Info, Read::Info),
            (Act::Conversation, Read::Conversation),
        ] {
            if !open.structured && matches!(read, Read::Conversation) {
                continue;
            }
            self.command(open.binding.as_ref().map_or_else(
                || Command::Act {
                    machine: open.machine.clone(),
                    session: open.session,
                    act,
                },
                |binding| {
                    Command::SessionAccess(Access::Read {
                        binding: binding.clone(),
                        read,
                    })
                },
            ));
        }
    }

    /// Apply the saved grouping and default reasoning disclosure to the chat.
    pub(crate) fn conversation_display(
        &mut self,
        display: ConversationDisplay,
        expand_reasoning: bool,
    ) {
        self.areas
            .conversation
            .apply_display(display_mode(display), expand_reasoning);
    }

    /// Records of the session followed.
    pub(crate) fn conversation_records(
        &mut self,
        session: &SessionId,
        records: &[EventRecord],
        cx: &mut Context<'_, Self>,
    ) {
        if self.areas.conversation.take(session, records) {
            self.find_grew(cx);
            // A fork's `forked` line came: its origin is read (`origin`).
            self.origin_read();
        }
    }

    /// A session act answered. The fleet's card and the frame's notice
    /// follow every answer; what the answer does to the conversation's own
    /// state happens only when it is for the session shown
    /// ([`ConversationArea::answered`]).
    pub(crate) fn acted(&mut self, answer: ActAnswer, cx: &mut Context<'_, Self>) {
        // A terminal session's log, read whole (`terminal`).
        if self.terminal_acted(&answer, cx) {
            cx.notify();
            return;
        }
        match &answer.result {
            Ok(Acted::Session(info)) => {
                let card = Card::from_session(&answer.machine, info);
                if let Some(machine) = self
                    .fleet
                    .machines
                    .iter_mut()
                    .find(|machine| machine.name == answer.machine)
                    && let Some(slot) = machine
                        .sessions
                        .iter_mut()
                        .find(|slot| slot.session == card.session)
                {
                    *slot = card;
                }
            }
            Ok(Acted::Deleted(deleted)) => {
                if let Some(machine) = self
                    .fleet
                    .machines
                    .iter_mut()
                    .find(|machine| machine.name == answer.machine)
                {
                    machine
                        .sessions
                        .retain(|card| card.session != answer.session);
                }
                let words = self.t.lang.conversation();
                let kept = deleted
                    .worktree
                    .as_ref()
                    .map(|worktree| words.deleted_worktree(&worktree.outcome));
                self.notice = Some(kept.map_or_else(
                    || words.session_deleted().to_owned(),
                    |kept| format!("{}. {kept}", words.session_deleted()),
                ));
            }
            // A fork's new session is listed at once (the list's next
            // read would list it too).
            Ok(Acted::Forked(info)) => self.fleet.add_session(&answer.machine, info),
            Ok(Acted::Done | Acted::Conversation(_) | Acted::Log(_)) | Err(_) => {}
        }
        // A fork's origin read (its answer is for the origin, not the
        // session shown).
        self.origin_answered(&answer, cx);
        // Started again: the session area follows it afresh (the node ends
        // a follow at the final status), as a send to an ended session
        // does.
        let again = (answer.kind == ActKind::StartAgain
            && matches!(&answer.result, Ok(Acted::Session(info)) if is_live(info))
            && self.areas.conversation.shown.as_ref().is_some_and(|shown| {
                shown.machine == answer.machine && shown.session == answer.session
            }))
        .then_some(answer.session);
        // A rewind's answer for the session shown lifts its menu's lock
        // and puts the message back (`rewind`).
        if self
            .areas
            .conversation
            .shown
            .as_ref()
            .is_some_and(|shown| shown.machine == answer.machine && shown.session == answer.session)
        {
            self.rewind_answered(&answer);
            self.fork_answered(&answer);
            self.empty_fork_removed(&answer);
        }
        self.queue_take_answered(&answer, cx);
        // A rename the dialog sent settles there (TRACKER 800); its
        // refusal is said under the field, not again under the title.
        let renamed = self.rename_acted(&answer, cx);
        match self.areas.conversation.answered(answer) {
            Followup::ReadWaiting => self.act(Act::Conversation),
            Followup::RetryQuestion => {
                if let Some(form) = &mut self.areas.conversation.answering {
                    form.retry(cx);
                }
            }
            Followup::None => {}
        }
        if renamed {
            self.areas.conversation.refused = None;
        }
        if let Some(session) = again {
            self.resumed(session, cx);
        }
        cx.notify();
    }

    /// The session shown lost its machine's connection (see `lost`).
    pub(crate) fn session_lost(&mut self, session: SessionId, why: String) {
        let area = &mut self.areas.conversation;
        if area
            .shown
            .as_ref()
            .is_some_and(|shown| shown.session == session)
        {
            area.lost = Some(why);
        }
    }

    /// A fleet read. The bar's lost line follows the machine's link on
    /// one offline→online change, and a structured session's follow
    /// opens again then. A later read while the link stays online does
    /// not: a follow that failed (the session is gone) keeps its line.
    /// An idle session sends no record, so the edge is what clears it.
    pub(crate) fn session_header_follows_link(&mut self, cx: &mut Context<'_, Self>) {
        let Some(shown) = self.areas.conversation.shown.clone() else {
            return;
        };
        let online = self
            .fleet
            .online()
            .any(|machine| machine.name == shown.machine);
        if !self.areas.conversation.link_edge(online) {
            return;
        }
        let reopen = self.areas.session.open.as_ref().filter(|open| {
            open.structured && open.machine == shown.machine && open.session == shown.session
        });
        if let Some(open) = reopen {
            self.command(crate::areas::session::follow_command(open));
        }
        cx.notify();
    }

    /// Bring record `seq` of the session shown into view (the inbox
    /// opening a session at what it lists; call it after the session area
    /// opened the session).
    pub(crate) fn conversation_reveal(&mut self, seq: EventSeq, cx: &mut Context<'_, Self>) {
        self.areas.conversation.reveal(seq);
        cx.notify();
    }

    /// Open or close a run of tool calls in the conversation at `seat`.
    pub(crate) fn toggle_run(&mut self, seat: &Seat, lead: usize, cx: &mut Context<'_, Self>) {
        let before = seat.origin_height(self);
        if let Some(area) = seat.get_mut(self) {
            area.toggle_run(lead);
            self.origin_toggled(seat, before);
            cx.notify();
        }
    }

    /// Open or close one entry's disclosure in the conversation at `seat`.
    pub(crate) fn toggle_entry(&mut self, seat: &Seat, entry: usize, cx: &mut Context<'_, Self>) {
        let before = seat.origin_height(self);
        if let Some(area) = seat.get_mut(self) {
            area.toggle_entry(entry);
            self.origin_toggled(seat, before);
            cx.notify();
        }
    }

    /// The node book renamed machine `from` to `to` (Settings › Machines,
    /// once the book took the edit; a failed edit calls nothing): the
    /// session shown on it follows the name. Nothing is asked of the
    /// machine.
    #[expect(
        dead_code,
        reason = "Settings › Machines (track E2) calls it; remove with its first call"
    )]
    pub(crate) fn conversation_machine_renamed(
        &mut self,
        from: &str,
        to: &str,
        cx: &mut Context<'_, Self>,
    ) {
        if let Some(shown) = self.areas.conversation.shown.as_mut()
            && shown.machine_renamed(from, to)
        {
            cx.notify();
        }
    }

    /// The node book forgot machine `name` (once the book took it): a
    /// session shown on it is closed here, its state dropped. Nothing is
    /// stopped or deleted on the machine.
    #[expect(
        dead_code,
        reason = "Settings › Machines (track E2) calls it; remove with its first call"
    )]
    pub(crate) fn conversation_machine_forgotten(
        &mut self,
        name: &str,
        cx: &mut Context<'_, Self>,
    ) {
        let area = &mut self.areas.conversation;
        if area.shown.as_ref().is_some_and(|shown| shown.on(name)) {
            area.clear();
            cx.notify();
        }
    }
}

impl ConversationArea {
    fn apply_display(&mut self, display: ConversationDisplay, expand_reasoning: bool) {
        if self.display == display && self.expand_reasoning == expand_reasoning {
            return;
        }
        let regroup =
            self.display != ConversationDisplay::Full || display != ConversationDisplay::Full;
        let reading_entry = (!self.list.following())
            .then(|| self.list.top().0.checked_sub(self.head()))
            .flatten()
            .and_then(|row| self.rows.entry(row));
        self.display = display;
        self.expand_reasoning = expand_reasoning;
        if let Some(origin) = self.origin.area_mut() {
            origin.apply_display(display, expand_reasoning);
        }
        if regroup {
            self.refresh_folds();
            self.open_runs.clear();
            self.rows_again();
            self.list.reset(self.at(self.rows.len()));
            if let Some(row) = reading_entry.and_then(|entry| self.row_of(entry)) {
                self.list.reveal(self.at(row), Reveal::Top);
            }
            self.tail_dropped();
        } else {
            self.list.changed(0..self.list.rows());
        }
    }
}
