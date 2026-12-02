//! What comes into the conversation from the node: an act's answer
//! ([`ConversationArea::answered`]) and a batch of the session's records
//! ([`ConversationArea::take`]), each applied only when it is for the
//! session shown.

use vessel_app_link::{ActAnswer, ActFailed, ActKind, Acted};
use vessel_app_view::timeline::{Live, Logs, outline};
use vessel_proto::{EventRecord, SessionId};

use super::ConversationArea;
use super::area::{Followup, LinkSample};

/// One reopen: the last sample was offline, the link is online now, and
/// the lost line is up. The first sample only records the link. A follow
/// that fails while the link stays online is not another edge.
pub(crate) fn follow_edge(sample: LinkSample, online: bool, lost: bool) -> bool {
    matches!(sample, LinkSample::Offline) && online && lost
}

impl ConversationArea {
    /// What an act's answer does to the conversation's own state, only
    /// when it is for the session shown now: a late answer for a session
    /// the person has left, or one that arrives after the machine's
    /// connection was lost, changes nothing here (track V1's review: it
    /// cleared the shown session's lost connection, put another
    /// session's refusal in its bar, and re-read it).
    ///
    /// `lost` is not cleared by an answer: an act answered does not mean
    /// the session's records flow again; records arriving do
    /// ([`Self::take`]).
    pub(crate) fn answered(&mut self, answer: ActAnswer) -> Followup {
        let for_shown = self.shown.as_ref().is_some_and(|shown| {
            shown.machine == answer.machine && shown.session == answer.session
        });
        if !for_shown || self.read_answered(&answer) {
            return Followup::None;
        }
        if let ActKind::Answer(id) = answer.kind
            && !self.answering.as_ref().is_some_and(|form| form.pending(id))
        {
            return Followup::None;
        }
        if matches!(answer.kind, ActKind::StartAgain | ActKind::Wake) {
            self.restarting = false;
            self.again_refused = None;
            // The node's refusal is said under the ended banner, in the
            // words for it; a lost connection stays the bar's.
            if let Err(ActFailed {
                code: code @ Some(_),
                message,
            }) = &answer.result
            {
                self.again_refused = Some((*code, message.clone()));
                return Followup::None;
            }
        }
        // A refused rewind or fork is the notice's (Paseo's toast), said
        // by `rewind` and `fork`, not a refusal beside a control.
        if matches!(answer.kind, ActKind::Rewind | ActKind::Fork)
            && matches!(answer.result, Err(ActFailed { code: Some(_), .. }))
        {
            return Followup::None;
        }
        match answer.result {
            Ok(Acted::Session(info)) => {
                self.refused = None;
                self.info = Some(info);
            }
            Ok(Acted::Deleted(_)) => {
                self.refused = None;
                self.info = None;
            }
            // The new session's; the one shown stands as it was.
            Ok(Acted::Forked(_)) => self.refused = None,
            // Another session's log (a fork's origin, `origin`).
            Ok(Acted::Log(_)) => {}
            Ok(Acted::Done) => {
                self.refused = None;
                // An answer went: what still waits is read again, so a
                // request drawn from the node's word goes once settled.
                if matches!(answer.kind, ActKind::Permit | ActKind::Answer(_)) {
                    return Followup::ReadWaiting;
                }
            }
            Ok(Acted::Conversation(held)) => self.live = Live::of(&held),
            // No code: the node never answered (the connection failed), so
            // it is the session's lost connection, said once in the bar,
            // not a refusal beside a control.
            Err(ActFailed {
                code: None,
                message,
            }) => self.lost = Some(message),
            Err(failed) => {
                self.refused = Some((answer.kind, failed.message));
                if matches!(answer.kind, ActKind::Answer(_)) {
                    return Followup::RetryQuestion;
                }
            }
        }
        Followup::None
    }

    /// Note this fleet sample of the shown machine's link. The lost line
    /// clears on one offline→online edge, not on every online read: an
    /// idle session sends no records, so the link is what clears it, and
    /// a follow that fails while the link stays online keeps the line.
    /// Whether this sample is that edge.
    pub(crate) fn link_edge(&mut self, online: bool) -> bool {
        let reopen = follow_edge(self.link_sample, online, self.lost.is_some());
        self.link_sample = if online {
            LinkSample::Online
        } else {
            LinkSample::Offline
        };
        if reopen {
            self.lost = None;
        }
        reopen
    }

    /// Fold in `records` of `session`, when it is the session shown:
    /// whether a row changed (the list is told which).
    pub(crate) fn take(&mut self, session: &SessionId, records: &[EventRecord]) -> bool {
        if self
            .shown
            .as_ref()
            .is_none_or(|shown| shown.session != *session)
        {
            return false;
        }
        self.fold_records(records)
    }

    /// One fold path after the owner has checked identity/ingress. The legacy
    /// selected wrapper above retains its original exact-session guard.
    pub(super) fn fold_records(&mut self, records: &[EventRecord]) -> bool {
        // Records arriving for this session: the connection is back.
        self.lost = None;
        self.follow_parking(records);
        let rows_before = self.rows.len();
        let change = self.timeline.apply(records);
        if change.is_empty(self.timeline.entries().len()) {
            return false;
        }
        self.tail_took(change.added_from);
        self.origin_seen(change.added_from);
        // A batch after the first read: what it brings arrives on screen.
        if change.added_from > 0 {
            self.fresh = Some((change.added_from, std::time::Instant::now()));
        }
        let previous_turns = std::mem::take(&mut self.turn_folds);
        self.refresh_folds();
        let changed_turn = self.turn_folds.changed_from(&previous_turns);
        self.logs = Logs::of(self.timeline.entries());
        self.outline = outline(self.timeline.entries());
        // The rail lists the conversation's prompts: not what a rewind
        // left behind.
        let timeline = &self.timeline;
        self.outline.retain(|item| !timeline.rewound(item.entry));
        self.rows_again();
        let rows_after = self.rows.len();
        // Completing a turn can replace already drawn rows back to its
        // prompt. Start at the earlier of that prompt and the changed data.
        let first_changed = change
            .changed
            .first()
            .copied()
            .unwrap_or(change.added_from)
            .min(change.added_from)
            .min(changed_turn.unwrap_or(usize::MAX));
        let from = self
            .row_of(first_changed)
            .unwrap_or(rows_before)
            .min(rows_before);
        self.list.splice(
            self.at(from)..self.at(rows_before),
            rows_after.saturating_sub(from),
        );
        // A fork that never held a conversation shows no origin (F2).
        self.origin_dropped();
        self.revealed();
        true
    }

    /// The session's own `parked` and `woken` records keep the session's
    /// description current, so the bar and the banner say released or not
    /// as the timeline does (the description is read only when the
    /// session opens and after an act). In order: a log read from its
    /// start ends where the session stands.
    fn follow_parking(&mut self, records: &[EventRecord]) {
        let Some(info) = self.info.as_mut() else {
            return;
        };
        info.parked = vessel_app_view::session::parked_after(info.parked.take(), records);
    }
}
