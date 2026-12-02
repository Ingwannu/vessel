//! Bind script requests from a selected checkout to the node the user saw.

use std::time::Duration;

use vessel_app_view::workspace::problem::Problem;
use vessel_client::{NodeClient, Unary};
use vessel_proto::ErrorCode;
use vessel_proto::scripts::{ListScripts, RestartScript, RunScript, ScriptPlace};
use vessel_proto::terminals::KillTerminal;

use super::{Answer, ScriptAction, ScriptChange, ScriptChangeReceipt, ScriptRead};

const SCRIPT_DEADLINE: Duration = Duration::from_secs(30);

pub(super) async fn list(client: &NodeClient, ask: ScriptRead) -> Answer {
    let result = if ask.node.is_some_and(|node| node != client.node().id) {
        Err(node_changed())
    } else {
        call(
            client,
            ListScripts {
                place: ScriptPlace::Session {
                    session: ask.session,
                },
            },
        )
        .await
        .map(Box::new)
    };
    Answer::Scripts { ask, result }
}

pub(super) async fn change(client: &NodeClient, ask: ScriptChange) -> Answer {
    let result = if ask.node == client.node().id {
        match &ask.action {
            ScriptAction::Run(script) => call(
                client,
                RunScript {
                    place: ScriptPlace::Session {
                        session: ask.session,
                    },
                    script: script.clone(),
                },
            )
            .await
            .map(|outcome| ScriptChangeReceipt::Run(Box::new(outcome))),
            ScriptAction::Restart(terminal) => call(
                client,
                RestartScript {
                    terminal: *terminal,
                },
            )
            .await
            .map(|outcome| ScriptChangeReceipt::Run(Box::new(outcome))),
            ScriptAction::Stop(terminal) => call(
                client,
                KillTerminal {
                    terminal: *terminal,
                },
            )
            .await
            .map(|_| ScriptChangeReceipt::Stopping),
        }
    } else {
        Err(node_changed())
    };
    Answer::ScriptChanged { ask, result }
}

fn node_changed() -> Problem {
    Problem::Node {
        code: ErrorCode::Conflict,
        message: "the workspace's connected node changed".to_owned(),
    }
}

async fn call<R: Unary>(client: &NodeClient, request: R) -> Result<R::Response, Problem> {
    // A lost reply must release the UI's one in-flight slot. The caller
    // refreshes its receipt without attempting the command again.
    tokio::time::timeout(SCRIPT_DEADLINE, super::calls::call(client, request))
        .await
        .map_err(|elapsed| Problem::Gone(elapsed.to_string()))?
}
