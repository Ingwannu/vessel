//! The confirmed startup policy and one in-flight write for an Agents visit.
//! Read-back after a refused write may find a durably saved Off.

use vessel_proto::ProtocolVersion;
use vessel_proto::automation::PromptText;
use vessel_proto::restart::{RESTART_RECOVERY_PROTOCOL, RestartRecovery, SetRestartRecovery};

use crate::devices::Ticket;
use crate::idle_release::Problem;

/// The shared wire capability gates an explicit read, including default Off.
#[must_use]
pub fn supported(protocol: Option<ProtocolVersion>) -> bool {
    protocol
        .zip(RESTART_RECOVERY_PROTOCOL)
        .is_some_and(|(spoken, required)| spoken >= required)
}

/// The typed result of a write, including the read-back after a failure.
#[derive(Debug, Clone)]
pub enum Write {
    /// This exact policy was acknowledged.
    Confirmed(RestartRecovery),
    /// Keep the original failure even if the read-back shows a changed value.
    Refused {
        /// The safe failure code.
        problem: Problem,
        /// The latest confirmed policy, when the refresh succeeded.
        observed: Option<RestartRecovery>,
    },
}

/// The current editor may react only to the write that owned its ticket.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Settlement {
    /// This visit did not issue that write, or it has already settled.
    Stale,
    /// The write was confirmed and the editor may close.
    Confirmed,
    /// Keep the draft and display the recorded failure.
    Refused,
}

#[derive(Debug)]
enum State {
    Unavailable,
    Reading(Ticket),
    Ready {
        policy: RestartRecovery,
        pending: Option<Ticket>,
        refused: Option<Problem>,
    },
}

/// One visit's recovery data, separate from the ordinary settings snapshot.
#[derive(Debug)]
pub struct Page(State);

impl Page {
    /// Hidden until the selected node answers the explicit recovery read.
    #[must_use]
    pub const fn reading(ticket: Option<Ticket>) -> Self {
        match ticket {
            Some(ticket) => Self(State::Reading(ticket)),
            None => Self(State::Unavailable),
        }
    }

    /// Admit only an initial reply from this visit.
    pub fn read(&mut self, ticket: Ticket, result: Result<RestartRecovery, Problem>) {
        if matches!(self.0, State::Reading(pending) if pending == ticket) {
            self.0 = match result {
                Ok(policy) => State::Ready {
                    policy,
                    pending: None,
                    refused: None,
                },
                Err(_) => State::Unavailable,
            };
        }
    }

    /// The displayed policy changes only with a confirmed receipt or read-back.
    #[must_use]
    pub const fn policy(&self) -> Option<&RestartRecovery> {
        match &self.0 {
            State::Ready { policy, .. } => Some(policy),
            State::Unavailable | State::Reading(_) => None,
        }
    }

    /// The switch, editor and dismiss actions wait for the whole write outcome.
    #[must_use]
    pub const fn saving(&self) -> bool {
        matches!(
            self.0,
            State::Ready {
                pending: Some(_),
                ..
            }
        )
    }

    /// The refusal remains visible through a successful read-back.
    #[must_use]
    pub const fn refused(&self) -> Option<Problem> {
        match self.0 {
            State::Ready { refused, .. } => refused,
            State::Unavailable | State::Reading(_) => None,
        }
    }

    /// Opening or dismissing the editor starts a fresh error presentation.
    pub fn clear_refusal(&mut self) {
        if let State::Ready { refused, .. } = &mut self.0 {
            *refused = None;
        }
    }

    /// Change recovery admission while preserving the saved prompt.
    pub fn toggle(&mut self, ticket: Ticket) -> Option<SetRestartRecovery> {
        let enabled = !self.policy()?.enabled;
        self.begin(
            ticket,
            SetRestartRecovery {
                enabled: Some(enabled),
                prompt: None,
            },
        )
    }

    /// Send exactly the edited prompt while preserving the enable choice.
    pub fn save(&mut self, ticket: Ticket, draft: Draft) -> Option<SetRestartRecovery> {
        let Draft::Changed(prompt) = draft else {
            return None;
        };
        self.begin(
            ticket,
            SetRestartRecovery {
                enabled: None,
                prompt: Some(prompt),
            },
        )
    }

    fn begin(&mut self, ticket: Ticket, patch: SetRestartRecovery) -> Option<SetRestartRecovery> {
        let State::Ready {
            pending, refused, ..
        } = &mut self.0
        else {
            return None;
        };
        if pending.is_some() {
            return None;
        }
        *pending = Some(ticket);
        *refused = None;
        Some(patch)
    }

    /// Apply only the pending write, identifying its effect on the editor.
    pub fn written(&mut self, ticket: Ticket, result: Write) -> Settlement {
        let State::Ready {
            policy,
            pending,
            refused,
        } = &mut self.0
        else {
            return Settlement::Stale;
        };
        if *pending != Some(ticket) {
            return Settlement::Stale;
        }
        *pending = None;
        match result {
            Write::Confirmed(confirmed) => {
                *policy = confirmed;
                Settlement::Confirmed
            }
            Write::Refused { problem, observed } => {
                if let Some(observed) = observed {
                    *policy = observed;
                }
                *refused = Some(problem);
                Settlement::Refused
            }
        }
    }
}

/// Local validation for the field owned by the native editor.
pub enum Draft {
    /// Matches the last confirmed text.
    Unchanged,
    /// Empty or all whitespace. The recovery prompt is required.
    Blank,
    /// Exceeds the byte bound or contains a disallowed control character.
    Invalid,
    /// The bounded nonblank value, with leading and trailing text kept.
    Changed(PromptText),
}

impl std::fmt::Debug for Draft {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Unchanged => "Draft::Unchanged",
            Self::Blank => "Draft::Blank",
            Self::Invalid => "Draft::Invalid",
            // Diagnostics may identify the draft state without exposing its text.
            Self::Changed(_) => "Draft::Changed(<redacted>)",
        })
    }
}

impl Draft {
    /// Compare exact text and validate with the same parser as the node.
    #[must_use]
    pub fn of(policy: &RestartRecovery, text: &str) -> Self {
        if text == policy.prompt.as_str() {
            Self::Unchanged
        } else if text.trim().is_empty() {
            Self::Blank
        } else {
            text.parse().map_or(Self::Invalid, Self::Changed)
        }
    }

    /// True when Save can submit a change.
    #[must_use]
    pub const fn changed(&self) -> bool {
        matches!(self, Self::Changed(_))
    }
}

#[cfg(test)]
mod tests;
