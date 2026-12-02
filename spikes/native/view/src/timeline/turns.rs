//! Completed turns retain their prompt and last reply. The view projects
//! entries by index so folding never mutates the underlying conversation.

use super::{EntryKind, RunSummary, Timeline};

/// The summary hosted on a completed turn's original prompt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnFold {
    /// The prompt that remains visible.
    pub lead: usize,
    /// The final assistant line that remains visible.
    pub reply: usize,
    /// The work before that reply.
    pub summary: RunSummary,
}

/// Disjoint completed turns, in chronological order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TurnFolds(Vec<TurnFold>);

impl TurnFolds {
    /// Fold only answered turns with visible work before their final reply.
    /// A partially loaded turn without its prompt and a live turn stay open.
    #[must_use]
    pub fn of(timeline: &Timeline) -> Self {
        let mut folds = Vec::new();
        let mut prompt = None;
        for (index, entry) in timeline.entries().iter().enumerate() {
            if timeline.rewound(index) {
                continue;
            }
            if matches!(entry.kind, EntryKind::Prompt(_)) {
                close(&mut folds, timeline, prompt.replace(index), index);
            } else if matches!(
                entry.kind,
                EntryKind::TurnEnded { .. } | EntryKind::TurnFailed { .. }
            ) {
                close(&mut folds, timeline, prompt.take(), index);
            }
        }
        if !timeline.in_turn() {
            close(&mut folds, timeline, prompt, timeline.entries().len());
        }
        Self(folds)
    }

    /// Summary attached to this exact prompt.
    #[must_use]
    pub fn at(&self, index: usize) -> Option<&TurnFold> {
        let turn = self.at_or_before(index)?;
        (turn.lead == index).then_some(turn)
    }

    /// Turn whose summary can replace this interior index. Final replies,
    /// prompts and post-answer records are outside the folded interval.
    #[must_use]
    pub fn body_of(&self, index: usize) -> Option<&TurnFold> {
        let turn = self.at_or_before(index)?;
        (index > turn.lead && index < turn.reply).then_some(turn)
    }

    fn at_or_before(&self, index: usize) -> Option<&TurnFold> {
        let next = self.0.partition_point(|turn| turn.lead <= index);
        self.0.get(next.checked_sub(1)?)
    }

    /// Earliest summary changed by newly completed or recomposed history.
    #[must_use]
    pub fn changed_from(&self, previous: &Self) -> Option<usize> {
        let same = self
            .0
            .iter()
            .zip(&previous.0)
            .take_while(|(current, before)| current == before)
            .count();
        self.0
            .get(same)
            .into_iter()
            .chain(previous.0.get(same))
            .map(|turn| turn.lead)
            .min()
    }
}

/// Leave user inputs, unsettled actions and control records visible even
/// inside a folded range. Never hide a decision the person still owns.
pub(super) fn folded_kind(kind: &EntryKind) -> bool {
    matches!(
        kind,
        EntryKind::Message { .. }
            | EntryKind::Thought { .. }
            | EntryKind::Tool(_)
            | EntryKind::Plan { .. }
            | EntryKind::Question {
                outcome: Some(_),
                ..
            }
    ) || matches!(kind, EntryKind::Permission(permission) if permission.outcome.is_some())
}

fn close(folds: &mut Vec<TurnFold>, timeline: &Timeline, prompt: Option<usize>, end: usize) {
    let Some(lead) = prompt else {
        return;
    };
    let from = lead.saturating_add(1);
    let Some(entries) = timeline.entries().get(from..end) else {
        return;
    };
    let Some(offset) = entries.iter().enumerate().rposition(|(at, entry)| {
        !timeline.rewound(from.saturating_add(at))
            && matches!(entry.kind, EntryKind::Message { .. })
    }) else {
        return;
    };
    let Some(body) = entries.get(..offset) else {
        return;
    };
    let mut summary = RunSummary::default();
    let mut intermediate = false;
    for (index, entry) in body.iter().enumerate() {
        if timeline.rewound(from.saturating_add(index)) {
            continue;
        }
        if let EntryKind::Tool(tool) = &entry.kind {
            summary.count(tool.kind);
        } else if matches!(entry.kind, EntryKind::Message { .. }) {
            intermediate = true;
        }
    }
    // A single reply, or only reasoning followed by a reply, needs no
    // extra disclosure. This is the same threshold as Paseo's turn fold.
    if intermediate || summary != RunSummary::default() {
        folds.push(TurnFold {
            lead,
            reply: from.saturating_add(offset),
            summary,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vessel_proto::{AgentEvent, ContentBlock, EventRecord, EventSeq, SessionEvent, StopReason};

    fn record(seq: u64, event: AgentEvent) -> EventRecord {
        EventRecord {
            seq: EventSeq::new(seq),
            at: chrono::DateTime::UNIX_EPOCH,
            event: SessionEvent::Agent { event },
        }
    }

    #[test]
    fn a_partial_turn_and_a_thought_only_turn_keep_their_rows() {
        let text = |value: &str| ContentBlock::Text {
            text: value.to_owned(),
        };
        let ended = || AgentEvent::TurnEnded {
            reason: StopReason::EndTurn,
            usage: None,
            point: None,
        };
        let message = |value| AgentEvent::MessageChunk {
            content: text(value),
        };
        let mut timeline = Timeline::default();
        let _change = timeline.apply(&[
            record(1, message("Partial history")),
            record(
                2,
                AgentEvent::ThoughtChunk {
                    content: text("Reasoning"),
                },
            ),
            record(3, message("Partial final")),
            record(4, ended()),
            record(
                5,
                AgentEvent::TurnStarted {
                    content: vec![text("Question")],
                },
            ),
            record(
                6,
                AgentEvent::ThoughtChunk {
                    content: text("Only a thought"),
                },
            ),
            record(7, message("Answer")),
            record(8, ended()),
        ]);
        assert_eq!(TurnFolds::of(&timeline), TurnFolds::default());
    }
}
