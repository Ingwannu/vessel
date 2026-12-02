//! Canonical display and private correlation values and direct-start receipts.
//! Provider parsing, execution, authority and session ownership stay outside proto.
pub mod admission;
mod detail;
mod execution;
mod identity;
mod measure;
mod notice;
mod permission;
mod question;
mod receipt;
mod recovery;
mod submission;

pub use detail::*;
pub use execution::{ExecutionInvalidation, FinishGrantCeiling, ParentExecutionStamp};
pub use identity::*;
pub use measure::{DetailCount, DetailIndex, DetailOffset, ToolByteCount, ToolExitCode};
pub use notice::{NoticeCheckpoint, NoticeKey, NoticeRequest};

/// The wider timeline values remain unassigned.
pub const TIMELINE_PARITY: Option<crate::ProtocolVersion> = None;

/// Keyed direct prompt submission and its exact read-only receipt observation.
pub const PROMPT_RECEIPT_PROTOCOL: Option<crate::ProtocolVersion> =
    Some(crate::ProtocolVersion::new(56));

// Standalone values only: no request-field, event or method attachment.
pub use permission::{
    PermissionAction, PermissionActionIntent, PermissionActionVariant, PermissionBehavior,
    PermissionDeliveryState, PermissionKind, PermissionPresentation,
};
pub use question::{
    EmptyAnswerPolicy, QuestionDeliveryState, QuestionFieldPresentation, QuestionLifetime,
};
pub use receipt::{PromptReceipt, SubmitPrompt, SubmitPromptReply};
pub use recovery::{ObservePromptReceipt, ObservePromptReceiptReply, PromptReceiptBinding};
pub use submission::{
    NativeCommandRefusal, PromptDisposition, SubmissionAcceptedKind, SubmissionDelivery,
    SubmissionRefusal,
};
