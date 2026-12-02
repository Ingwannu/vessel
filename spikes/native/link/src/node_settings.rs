//! A selected machine's Agents and Terminals settings. Only Edit reads the private prompt.
//! Connection admission and the UI ticket jointly fence every receipt.

use vessel_app_view::connection::ConnectionContext;
use vessel_app_view::devices::Ticket;
use vessel_app_view::host_prompt::SavedPrompt;
use vessel_app_view::idle_release::Problem;
use vessel_app_view::restart_recovery::Write;
use vessel_proto::mcp::Injection;
use vessel_proto::parking::ParkAfter;
use vessel_proto::restart::{RestartRecovery, SetRestartRecovery};
use vessel_proto::settings::{AppendSystemPrompt, NodeSettings};

/// The exact admission and ticket that own an Agents settings request.
#[derive(Debug, Clone)]
pub struct Ask {
    /// The chosen machine's original connection.
    pub context: ConnectionContext,
    /// The corresponding page or editor request.
    pub ticket: Ticket,
    /// Only the requested field is read or written.
    pub request: Request,
}

/// Confirmed or requested installation policy for terminal agent hooks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalHooks {
    /// Install Vessel's hooks in supported agent configuration.
    Enabled,
    /// Remove only Vessel's hooks.
    Disabled,
}

impl TerminalHooks {
    /// Whether the peer speaks the existing terminal attention contract.
    #[must_use]
    pub fn supported(protocol: vessel_proto::ProtocolVersion) -> bool {
        vessel_proto::notifications::ATTENTION_NOTIFICATIONS_PROTOCOL
            .is_some_and(|required| protocol >= required)
    }
}

impl From<bool> for TerminalHooks {
    fn from(value: bool) -> Self {
        if value { Self::Enabled } else { Self::Disabled }
    }
}

/// Independent operations in host settings.
#[derive(Debug, Clone)]
pub enum Request {
    /// Read the ordinary settings, including available controls.
    Read,
    /// Change when idle agents are released.
    SetIdle(ParkAfter),
    /// Change tool injection on future launches.
    SetTools(Injection),
    /// Read the exact saved text through the Admin method.
    ReadPrompt,
    /// Patch the private prompt through the Admin settings writer.
    SavePrompt(AppendSystemPrompt),
    /// Explicitly negotiate and read the startup recovery policy.
    ReadRecovery,
    /// Change one startup recovery field.
    SaveRecovery(SetRestartRecovery),
    /// Read or change the terminal agent hook policy. Absent means read.
    TerminalHooks(Option<TerminalHooks>),
}

/// A settings result carries only its operation's value and safe failure.
#[derive(Debug, Clone)]
pub enum Reply {
    /// Ordinary settings read or idle-release write.
    Settings(Result<NodeSettings, Problem>),
    /// The switch position the tools writer confirmed.
    Tools(Result<Injection, Problem>),
    /// The private text for this editor.
    Prompt(Result<SavedPrompt, Problem>),
    /// The prompt writer committed the change.
    Saved(Result<(), Problem>),
    /// The startup recovery policy confirmed by the explicit read.
    Recovery(Result<RestartRecovery, Problem>),
    /// The result of a recovery write and, on failure, its read-back.
    RecoverySaved(Write),
    /// The terminal agent hooks policy in force.
    TerminalHooks(Result<TerminalHooks, Problem>),
}

/// A correlated settings receipt, with weak validity for queued replies.
#[derive(Debug, Clone)]
pub struct Answer {
    /// The original admission, never substituted by a later alias lookup.
    pub context: ConnectionContext,
    /// The page request that may consume this answer.
    pub ticket: Ticket,
    guard: Option<crate::DeliveryGuard>,
    reply: Reply,
}

impl Ask {
    /// Settle a request that never reached the node.
    #[must_use]
    pub fn refused(&self, problem: Problem) -> Answer {
        let reply = match self.request {
            Request::Read | Request::SetIdle(_) => Reply::Settings(Err(problem)),
            Request::SetTools(_) => Reply::Tools(Err(problem)),
            Request::ReadPrompt => Reply::Prompt(Err(problem)),
            Request::SavePrompt(_) => Reply::Saved(Err(problem)),
            Request::TerminalHooks(_) => Reply::TerminalHooks(Err(problem)),
            Request::ReadRecovery => Reply::Recovery(Err(problem)),
            Request::SaveRecovery(_) => Reply::RecoverySaved(Write::Refused {
                problem,
                observed: None,
            }),
        };
        Answer {
            context: self.context.clone(),
            ticket: self.ticket,
            guard: None,
            reply,
        }
    }
}

impl Answer {
    /// Consume the receipt only while its original lease is valid.
    #[must_use]
    pub fn into_reply(self) -> Option<Reply> {
        if let Some(guard) = self.guard {
            guard.validate(&self.context).ok()?;
        }
        Some(self.reply)
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod native;
