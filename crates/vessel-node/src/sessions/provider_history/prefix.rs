//! Compare the conversation already on screen before extending the journal.
//! Text content has no provider-independent message ID. Requiring a complete
//! role-and-text prefix avoids aligning on a duplicated user prompt alone.

use vessel_harness::{SavedMessage, SavedRole};
use vessel_proto::{AgentEvent, ContentBlock, SessionEvent};

const MAX_BYTES: usize = 8 * 1024 * 1024;
const MAX_MESSAGES: usize = 2_000;
const MAX_RECORDS: usize = 20_000;

#[derive(Default)]
pub(super) struct Prefix {
    messages: Vec<SavedMessage>,
    bytes: usize,
    records: usize,
    in_turn: bool,
}

impl Prefix {
    pub(super) fn observe(&mut self, event: &SessionEvent) -> bool {
        self.records = self.records.saturating_add(1);
        if self.records > MAX_RECORDS {
            return false;
        }
        match event {
            SessionEvent::Agent { event } => self.agent(event),
            SessionEvent::Rewound { .. } => false,
            SessionEvent::Status { status } => {
                if !status.is_live() {
                    self.in_turn = false;
                }
                true
            }
            SessionEvent::Terminal(_)
            | SessionEvent::ProfileChanged { .. }
            | SessionEvent::ModelCall(_)
            | SessionEvent::OptionsChanged { .. }
            | SessionEvent::Renamed { .. }
            | SessionEvent::QueueChanged { .. }
            | SessionEvent::CommandsChanged { .. }
            | SessionEvent::UsageChanged { .. }
            | SessionEvent::Parked { .. }
            | SessionEvent::Woken
            | SessionEvent::Forked { .. }
            | SessionEvent::Reloaded { .. } => true,
        }
    }

    fn agent(&mut self, event: &AgentEvent) -> bool {
        match event {
            AgentEvent::TurnStarted { content } => {
                self.in_turn = true;
                self.user(content)
            }
            AgentEvent::UserMessageChunk { content } => {
                self.in_turn || self.chunk(SavedRole::User, content)
            }
            AgentEvent::MessageChunk { content } => self.chunk(SavedRole::Assistant, content),
            AgentEvent::Steered { .. } => false,
            AgentEvent::TurnEnded { .. } | AgentEvent::TurnFailed { .. } => {
                self.in_turn = false;
                true
            }
            AgentEvent::Ready { .. }
            | AgentEvent::ThoughtChunk { .. }
            | AgentEvent::ToolCall(_)
            | AgentEvent::ToolCallUpdate(_)
            | AgentEvent::Plan { .. }
            | AgentEvent::PermissionRequested(_)
            | AgentEvent::PermissionResolved { .. }
            | AgentEvent::HarnessLog { .. }
            | AgentEvent::QuestionAsked(_)
            | AgentEvent::QuestionResolved { .. } => true,
        }
    }

    fn user(&mut self, content: &[ContentBlock]) -> bool {
        let mut first = true;
        for block in content {
            let ContentBlock::Text { text } = block else {
                return false;
            };
            if !self.add(SavedRole::User, text, !first) {
                return false;
            }
            first = false;
        }
        !first
    }

    fn chunk(&mut self, role: SavedRole, content: &ContentBlock) -> bool {
        match content {
            ContentBlock::Text { text } => self.add(role, text, true),
            ContentBlock::ResourceLink { .. }
            | ContentBlock::Opaque { .. }
            | ContentBlock::Attachment { .. }
            | ContentBlock::Context(_)
            | ContentBlock::Review(_) => false,
        }
    }

    fn add(&mut self, role: SavedRole, text: &str, merge: bool) -> bool {
        self.bytes = self.bytes.saturating_add(text.len());
        if self.bytes > MAX_BYTES || self.messages.len() >= MAX_MESSAGES {
            return false;
        }
        if merge && let Some(last) = self.messages.last_mut().filter(|last| last.role == role) {
            last.text.push_str(text);
        } else if !text.is_empty() {
            self.messages.push(SavedMessage {
                role,
                text: text.to_owned(),
            });
        }
        true
    }

    pub(super) fn missing(self, history: Vec<SavedMessage>) -> Option<Vec<SavedMessage>> {
        if self.messages.first()?.role != SavedRole::User {
            return None;
        }
        let mut unread = history.into_iter();
        for kept in &self.messages {
            let mut left = kept.text.as_str();
            while !left.is_empty() {
                let saved = unread.next()?;
                if saved.role != kept.role {
                    return None;
                }
                left = left.strip_prefix(&saved.text)?;
            }
        }
        Some(unread.collect())
    }
}
