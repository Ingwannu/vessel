//! Issue the existing settings calls through the shared connection fence.

use std::time::Duration;

use vessel_app_view::idle_release::Problem;
use vessel_app_view::restart_recovery::Write;
use vessel_client::Unary;
use vessel_proto::ErrorCode;
use vessel_proto::restart::{RestartRecovery, SetRestartRecovery};
use vessel_proto::settings::{GetAppendSystemPrompt, GetNodeSettings, SetNodeSettings};

use super::{Answer, Ask, Reply, Request, SavedPrompt, TerminalHooks};
use crate::connections::{RequestFailure, SelectedConnection, SendFailure};
use crate::{Event, State};

const SETTINGS_DEADLINE: Duration = Duration::from_secs(15);

impl State {
    /// Settings calls wait off the link's command loop so a node can retire.
    pub(crate) async fn node_settings(&self, ask: Ask) {
        let Ok(connected) = self.selected_connection(&ask.context) else {
            self.emit(Event::NodeSettings(ask.refused(Problem::Offline)))
                .await;
            return;
        };
        let events = self.events.clone();
        drop(tokio::spawn(async move {
            let answer = Answer {
                context: ask.context.clone(),
                ticket: ask.ticket,
                guard: Some(connected.delivery_guard()),
                reply: call(&connected, &ask.request).await,
            };
            let sent = connected
                .send_guarded(&events, Event::NodeSettings(answer))
                .await;
            drop(connected);
            if let Err(SendFailure::Refused(_)) = sent {
                let _closed = events
                    .send(Event::NodeSettings(ask.refused(Problem::Offline)))
                    .await;
            }
        }));
    }
}

async fn call(connected: &SelectedConnection, request: &Request) -> Reply {
    match request {
        Request::Read => Reply::Settings(rpc(connected, GetNodeSettings::default()).await),
        Request::SetIdle(park_after) => Reply::Settings(
            rpc(
                connected,
                SetNodeSettings {
                    park_after: Some(*park_after),
                    ..SetNodeSettings::default()
                },
            )
            .await,
        ),
        Request::SetTools(injection) => Reply::Tools(
            rpc(
                connected,
                SetNodeSettings {
                    vessel_tools: Some(*injection),
                    ..SetNodeSettings::default()
                },
            )
            .await
            .and_then(|settings| {
                settings
                    .vessel_tools
                    .ok_or(Problem::Refused(ErrorCode::Unsupported))
            }),
        ),
        Request::ReadPrompt => Reply::Prompt(
            rpc(connected, GetAppendSystemPrompt::default())
                .await
                .and_then(|prompt| {
                    SavedPrompt::from_wire(&prompt)
                        .map_err(|_error| Problem::Refused(ErrorCode::Internal))
                }),
        ),
        Request::SavePrompt(prompt) => Reply::Saved(
            rpc(
                connected,
                SetNodeSettings {
                    append_system_prompt: Some(prompt.clone()),
                    ..SetNodeSettings::default()
                },
            )
            .await
            .map(|_settings| ()),
        ),
        Request::TerminalHooks(change) => {
            Reply::TerminalHooks(terminal_hooks(connected, *change).await)
        }
        Request::ReadRecovery => Reply::Recovery(read_recovery(connected).await),
        Request::SaveRecovery(change) => {
            Reply::RecoverySaved(save_recovery(connected, change.clone()).await)
        }
    }
}

async fn terminal_hooks(
    connected: &SelectedConnection,
    change: Option<TerminalHooks>,
) -> Result<TerminalHooks, Problem> {
    // On an older peer an omitted field decodes to false. Only the
    // negotiated attention contract establishes a real Disabled setting.
    if !TerminalHooks::supported(connected.protocol()) {
        return Err(Problem::Refused(ErrorCode::Unsupported));
    }
    let settings = match change {
        None => rpc(connected, GetNodeSettings::default()).await?,
        Some(policy) => {
            rpc(
                connected,
                SetNodeSettings {
                    terminal_agent_hooks: Some(policy == TerminalHooks::Enabled),
                    ..SetNodeSettings::default()
                },
            )
            .await?
        }
    };
    Ok(TerminalHooks::from(settings.terminal_agent_hooks))
}

async fn rpc<R: Unary>(connected: &SelectedConnection, request: R) -> Result<R::Response, Problem> {
    tokio::time::timeout(SETTINGS_DEADLINE, connected.call(request))
        .await
        .map_err(|_elapsed| Problem::Refused(ErrorCode::Unavailable))?
        .map_err(problem)
}

async fn read_recovery(connected: &SelectedConnection) -> Result<RestartRecovery, Problem> {
    // An ordinary settings response can default this field on old peers.
    rpc(
        connected,
        GetNodeSettings {
            include_restart_recovery: true,
        },
    )
    .await
    .map(|settings| settings.restart_recovery)
}

async fn save_recovery(connected: &SelectedConnection, change: SetRestartRecovery) -> Write {
    match rpc(
        connected,
        SetNodeSettings {
            restart_recovery: Some(change),
            ..SetNodeSettings::default()
        },
    )
    .await
    {
        Ok(settings) => Write::Confirmed(settings.restart_recovery),
        // Off can be durably saved before cleanup fails. Read the owner again
        // and retain the original error, allowing for lost replies as well.
        Err(problem) => Write::Refused {
            problem,
            observed: read_recovery(connected).await.ok(),
        },
    }
}

/// Project the error code only. A peer can echo private text in its message.
fn problem(error: RequestFailure) -> Problem {
    use vessel_client::CallError;
    match error {
        RequestFailure::Refused(_) | RequestFailure::Call(CallError::Disconnected) => {
            Problem::Offline
        }
        RequestFailure::Call(CallError::Remote(error)) => Problem::Refused(error.code),
        RequestFailure::Call(
            CallError::NotInProtocol { .. } | CallError::UnassignedProtocol { .. },
        ) => Problem::Refused(ErrorCode::Unsupported),
        RequestFailure::Call(CallError::UnexpectedReply(_) | CallError::RequestIdsExhausted) => {
            Problem::Refused(ErrorCode::Internal)
        }
    }
}

#[cfg(test)]
mod tests;
