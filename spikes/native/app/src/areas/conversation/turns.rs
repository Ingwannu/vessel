//! Disclosure and row addressing for the view's completed-turn projection.

use super::{ConversationArea, Seat};
use crate::shell::Shell;
use vessel_app_kit::ui::Context;
use vessel_app_view::prefs::ConversationDisplay;
use vessel_app_view::timeline::{Folds, Rows, TurnFolds};

impl ConversationArea {
    pub(super) fn refresh_folds(&mut self) {
        self.folds = (self.display != ConversationDisplay::Full)
            .then(|| Folds::with_reasoning(self.timeline.entries(), self.expand_reasoning));
        self.turn_folds = if self.display == ConversationDisplay::CollapseTurns {
            TurnFolds::of(&self.timeline)
        } else {
            TurnFolds::default()
        };
    }

    /// Recompute the visible rows after records or disclosures change.
    pub(super) fn rows_again(&mut self) {
        self.rows = if self.display == ConversationDisplay::CollapseTurns {
            Rows::with_turns(
                self.timeline.entries(),
                self.folds.as_ref(),
                &self.logs,
                &self.open_runs,
                &self.turn_folds,
                &self.open_turns,
            )
        } else {
            Rows::of(
                self.timeline.entries().len(),
                self.folds.as_ref(),
                &self.logs,
                &self.open_runs,
            )
        };
    }

    /// A folded entry's location is its visible summary when closed.
    pub(super) fn row_of(&self, index: usize) -> Option<usize> {
        self.rows
            .row_index(index, self.folds.as_ref(), &self.logs)
            .or_else(|| {
                let turn = self.turn_folds.body_of(index)?;
                self.rows
                    .row_index(turn.lead, self.folds.as_ref(), &self.logs)
            })
    }

    /// Reveal a find or exact record inside a folded turn.
    pub(super) fn reveal_turn_entry(&mut self, index: usize) {
        if let Some(turn) = self.turn_folds.body_of(index)
            && !self.open_turns.contains(&turn.lead)
            && self.rows.row_index(index, None, &self.logs).is_none()
        {
            self.toggle_turn(turn.lead);
        }
    }

    fn toggle_turn(&mut self, lead: usize) {
        let Some(turn) = self.turn_folds.at(lead) else {
            return;
        };
        let reply = turn.reply;
        let Some(start) = self.row_of(lead) else {
            return;
        };
        let Some(end) = self.row_of(reply) else {
            return;
        };
        if !self.open_turns.remove(&lead) {
            let _new = self.open_turns.insert(lead);
        }
        self.rows_again();
        if let Some(after) = self.row_of(reply) {
            // Preserve unrelated rows and the final reply. The affected
            // interval can include user inputs which remain visible.
            self.list
                .splice(self.at(start)..self.at(end), after.saturating_sub(start));
        }
    }
}

impl Shell {
    /// Toggle only the turn owned by the row's captured conversation seat.
    pub(super) fn toggle_turn(&mut self, seat: &Seat, lead: usize, cx: &mut Context<'_, Self>) {
        let before = seat.origin_height(self);
        if let Some(area) = seat.get_mut(self) {
            area.toggle_turn(lead);
            self.origin_toggled(seat, before);
            cx.notify();
        }
    }
}
