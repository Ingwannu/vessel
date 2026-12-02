//! Retain only a clean, complete assistant reply associated with a prompt receipt.

use vessel_proto::automation::{RunEnd, RunOutput};
use vessel_proto::{
    AgentEvent, ContentBlock, EventRecord, EventSeq, SessionEvent, SessionId, StopReason,
};
use vessel_store::{CapturedRunReply, OwnedRunOutput, RunReplySpan};

use crate::automation::{schedules::Job, turns::Signal};

/// One turn's in-memory result. A later chunk cannot rehabilitate a discarded reply.
#[derive(Default)]
pub(super) struct Capture {
    first: Option<EventSeq>,
    visible: bool,
    text: Option<String>,
}

impl Capture {
    pub(super) fn start(&mut self, record: &EventRecord, receipt: Option<EventSeq>, prompt: &str) {
        let scheduled = matches!(&record.event,
            SessionEvent::Agent { event: AgentEvent::TurnStarted { content } }
                if matches!(content.as_slice(), [ContentBlock::Text { text }] if text == prompt));
        self.first = receipt.filter(|first| scheduled && *first == record.seq);
        self.visible = false;
        self.text = self.first.map(|_| String::new());
    }

    pub(super) fn invalidate(&mut self) {
        self.first = None;
        self.text = None;
    }

    pub(super) fn observe(&mut self, record: &EventRecord, signal: Option<&Signal<'_>>) {
        if self.first.is_none() {
            return;
        }
        if matches!(signal, Some(Signal::Asks(_)))
            || matches!(
                &record.event,
                SessionEvent::Agent {
                    event: AgentEvent::Steered { .. } | AgentEvent::UserMessageChunk { .. }
                } | SessionEvent::Forked { .. }
                    | SessionEvent::Rewound { .. }
                    | SessionEvent::Reloaded { .. }
            )
        {
            self.invalidate();
        } else if matches!(
            &record.event,
            SessionEvent::Agent {
                event: AgentEvent::ToolCall(_) | AgentEvent::ToolCallUpdate(_)
            }
        ) {
            // Tool output can contain ambient credentials with no typed secret marker.
            self.text = None;
        } else if let Some(Signal::Reply(chunk)) = signal {
            self.visible |= !chunk.trim().is_empty();
            if let Some(text) = &mut self.text {
                if text.len().saturating_add(chunk.len()) <= RunOutput::MAX_BYTES {
                    text.push_str(chunk);
                } else {
                    self.text = None;
                }
            }
        }
    }

    pub(super) fn finish(
        self,
        session: SessionId,
        last: EventSeq,
        end: &RunEnd,
    ) -> Option<(RunReplySpan, Option<RunOutput>)> {
        let first = self.first?;
        (self.visible
            && first < last
            && matches!(
                end,
                RunEnd::Turn {
                    reason: StopReason::EndTurn
                }
            ))
        .then(|| {
            (
                RunReplySpan {
                    session,
                    first,
                    last,
                },
                self.text
                    .filter(|text| !credential_shaped(text))
                    .and_then(|text| RunOutput::try_from(text).ok()),
            )
        })
    }
}

/// Reject obvious credentials even when the provider's full secret inventory is unavailable.
fn credential_shaped(text: &str) -> bool {
    let folded = text.to_ascii_lowercase();
    [
        "authorization",
        "bearer ",
        "private key",
        "password",
        "token",
        "credential",
        "secret",
        "api key",
        "api_key",
        "apikey",
        "sk-",
        "ghp_",
        "github_pat_",
        "xoxb-",
    ]
    .iter()
    .any(|marker| folded.contains(marker))
        || text
            .split(|ch: char| !(ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '/')))
            .any(|word| {
                word.len() >= 32
                    || (word.len() >= 24 && word.bytes().any(|byte| byte.is_ascii_digit()))
            })
}

pub(super) async fn checked(
    files: &crate::fleet::FleetFiles,
    job: &Job,
    finish: Option<(RunReplySpan, Option<RunOutput>)>,
) -> Option<CapturedRunReply> {
    let (span, text) = finish?;
    let output = if let Some(text) = text {
        let files = files.clone();
        tokio::task::spawn_blocking(move || {
            // A bad/unavailable credential store cannot make a reply eligible.
            crate::fleet::reply_clear_of_credentials(&files, text.as_str()).then_some(text)
        })
        .await
        .ok()
        .flatten()
        .map(|text| OwnedRunOutput {
            creator: job.defined_by.clone(),
            text,
        })
    } else {
        None
    };
    Some(CapturedRunReply { span, output })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::automation::turns::signal;

    fn record(seq: u64, event: AgentEvent) -> EventRecord {
        EventRecord {
            seq: EventSeq::new(seq),
            at: chrono::DateTime::UNIX_EPOCH,
            event: SessionEvent::Agent { event },
        }
    }

    fn started(seq: u64, prompt: &str) -> EventRecord {
        record(
            seq,
            AgentEvent::TurnStarted {
                content: vec![ContentBlock::Text {
                    text: prompt.to_owned(),
                }],
            },
        )
    }

    fn reply(capture: &mut Capture, seq: u64, part: &str) {
        let record = record(
            seq,
            AgentEvent::MessageChunk {
                content: ContentBlock::Text {
                    text: part.to_owned(),
                },
            },
        );
        capture.observe(&record, signal(&record.event).as_ref());
    }

    fn finish(capture: Capture) -> Option<(RunReplySpan, Option<RunOutput>)> {
        capture.finish(
            SessionId::random(),
            EventSeq::new(30),
            &RunEnd::Turn {
                reason: StopReason::EndTurn,
            },
        )
    }

    #[test]
    fn output_requires_the_exact_scheduled_prompt_and_uninterrupted_turn() {
        let mut captured = Capture::default();
        let receipt = Some(EventSeq::new(10));
        captured.start(&started(1, "Check."), receipt, "Check.");
        reply(&mut captured, 2, "Unrelated earlier reply.");
        captured.start(&started(10, "Check."), receipt, "Check.");
        reply(&mut captured, 11, "The report");
        reply(&mut captured, 12, " is ready.");
        let (span, output) = finish(captured).unwrap();
        assert_eq!(span.first, EventSeq::new(10));
        assert_eq!(output.unwrap().as_str(), "The report is ready.");

        let mut edited = Capture::default();
        edited.start(
            &started(10, "Someone edited the queue entry."),
            receipt,
            "Check.",
        );
        reply(&mut edited, 11, "A different prompt's answer.");
        assert!(finish(edited).is_none());

        let mut tainted = Capture::default();
        tainted.start(&started(10, "Check."), receipt, "Check.");
        let input = record(
            11,
            AgentEvent::UserMessageChunk {
                content: ContentBlock::Text {
                    text: "Another person's input.".to_owned(),
                },
            },
        );
        tainted.observe(&input, signal(&input.event).as_ref());
        reply(&mut tainted, 12, "A shared reply.");
        assert!(finish(tainted).is_none());
    }

    #[test]
    fn output_withholds_credentials_split_across_chunks_and_never_truncates() {
        let receipt = Some(EventSeq::new(10));
        let mut secret = Capture::default();
        secret.start(&started(10, "Check."), receipt, "Check.");
        reply(&mut secret, 11, "Bear");
        reply(&mut secret, 12, "er fixture-test-value");
        assert!(finish(secret).unwrap().1.is_none());

        let mut large = Capture::default();
        large.start(&started(10, "Check."), receipt, "Check.");
        reply(&mut large, 11, &"é".repeat(RunOutput::MAX_BYTES));
        reply(&mut large, 12, "Later bounded text.");
        assert!(finish(large).unwrap().1.is_none());
    }
}
