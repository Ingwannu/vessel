//! Exact-text projection and edit rules for a machine's private system prompt.
//! This model never fetches, logs or stores the text outside the editor.

use vessel_proto::settings::AppendSystemPrompt;

use crate::devices::Ticket;
use crate::idle_release::Problem;

/// A confirmed prompt projected into the editor. Debug never contains the text.
#[derive(Clone)]
pub struct SavedPrompt(Box<str>);

impl std::fmt::Debug for SavedPrompt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SavedPrompt(<redacted>)")
    }
}

impl SavedPrompt {
    /// Recover the exact stored string from its canonical wire representation.
    /// The launch accessor trims it, which would break Reset and dirty checking.
    ///
    /// # Errors
    /// Fails if the prompt's serialization cannot be decoded as a string.
    pub fn from_wire(prompt: &AppendSystemPrompt) -> Result<Self, serde_json::Error> {
        let wire = serde_json::to_string(prompt)?;
        serde_json::from_str(&wire).map(Self)
    }

    /// Borrow the saved value for initial display or Reset.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.0
    }
}

#[derive(Debug)]
enum Draft {
    Unchanged,
    Invalid,
    Changed(AppendSystemPrompt),
}

/// The editable draft and the single write that may be pending.
#[derive(Debug)]
pub struct Form {
    kept: SavedPrompt,
    draft: Draft,
    pending: Option<Ticket>,
    refused: Option<Problem>,
}

impl Form {
    /// Start from the text read when Edit opened.
    #[must_use]
    pub const fn new(kept: SavedPrompt) -> Self {
        Self {
            kept,
            draft: Draft::Unchanged,
            pending: None,
            refused: None,
        }
    }

    /// The exact persisted value to display or restore.
    #[must_use]
    pub fn kept(&self) -> &str {
        self.kept.text()
    }

    /// Keep only the validated patch. The text field owns the raw draft.
    pub fn edit(&mut self, text: &str) {
        if self.saving() {
            return;
        }
        self.refused = None;
        self.draft = if text == self.kept() {
            Draft::Unchanged
        } else {
            text.parse().map_or(Draft::Invalid, Draft::Changed)
        };
    }

    /// Restore the saved text without issuing a write.
    pub fn reset(&mut self) -> Option<&str> {
        if !self.can_reset() {
            return None;
        }
        self.refused = None;
        self.draft = Draft::Unchanged;
        Some(self.kept())
    }

    /// Reserve a save for a valid change only. Empty text is an explicit clear.
    pub fn save(&mut self, ticket: Ticket) -> Option<AppendSystemPrompt> {
        if self.saving() {
            return None;
        }
        let Draft::Changed(prompt) = &self.draft else {
            return None;
        };
        self.pending = Some(ticket);
        self.refused = None;
        Some(prompt.clone())
    }

    /// True only for a confirmed write by this editor. A refusal keeps the draft.
    pub fn answered(&mut self, ticket: Ticket, result: Result<(), Problem>) -> bool {
        if self.pending != Some(ticket) {
            return false;
        }
        self.pending = None;
        self.refused = result.err();
        self.refused.is_none()
    }

    /// True while the field and dismissal wait for the write receipt.
    #[must_use]
    pub const fn saving(&self) -> bool {
        self.pending.is_some()
    }

    /// Whether Reset would change the visible text.
    #[must_use]
    pub const fn can_reset(&self) -> bool {
        !self.saving() && !matches!(self.draft, Draft::Unchanged)
    }

    /// Whether Save can send a valid change.
    #[must_use]
    pub const fn can_save(&self) -> bool {
        !self.saving() && matches!(self.draft, Draft::Changed(_))
    }

    /// The draft exceeds the protocol bounds.
    #[must_use]
    pub const fn invalid(&self) -> bool {
        matches!(self.draft, Draft::Invalid)
    }

    /// The last write's safe failure, until the next edit or attempt.
    #[must_use]
    pub const fn refused(&self) -> Option<Problem> {
        self.refused
    }
}

#[cfg(test)]
mod tests;
