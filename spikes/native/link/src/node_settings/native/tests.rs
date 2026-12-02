//! The real Link actor sends narrow patches and fences a queued private read.

use super::*;
use crate::{Command, testing::actor::Actor};
use vessel_app_view::devices::Tickets;
use vessel_proto::mcp::Injection;
use vessel_proto::{Call, Outcome, Reply as WireReply, WireError};

async fn dispatch(actor: &mut Actor, request: Request) -> crate::testing::peer::Request {
    let context = actor.context();
    actor
        .dispatch(Command::NodeSettings(Ask {
            context,
            ticket: Tickets::default().next_ticket().unwrap(),
            request,
        }))
        .await;
    actor.request().await
}

async fn answer(actor: &mut Actor) -> Answer {
    let Event::NodeSettings(answer) = actor.next_event().await else {
        panic!("expected a settings answer");
    };
    assert_eq!(answer.context, actor.context());
    answer
}

#[tokio::test]
async fn tools_and_prompt_commands_send_only_the_target_field() {
    let mut actor = Actor::new("laptop").await;
    let tools = dispatch(&mut actor, Request::SetTools(Injection::On)).await;
    assert_eq!(
        tools.call,
        Call::SetNodeSettings(SetNodeSettings {
            vessel_tools: Some(Injection::On),
            ..SetNodeSettings::default()
        })
    );
    let snapshot =
        serde_json::from_str(r#"{"park_after":{"kind":"never"},"vessel_tools":true}"#).unwrap();
    tools
        .answer
        .send(Outcome::Ok(WireReply::SetNodeSettings(snapshot)))
        .unwrap();
    assert!(matches!(
        answer(&mut actor).await.into_reply(),
        Some(Reply::Tools(Ok(Injection::On)))
    ));

    let clear = vessel_proto::settings::AppendSystemPrompt::default();
    let save = dispatch(&mut actor, Request::SavePrompt(clear.clone())).await;
    assert_eq!(
        save.call,
        Call::SetNodeSettings(SetNodeSettings {
            append_system_prompt: Some(clear),
            ..SetNodeSettings::default()
        })
    );
    let raw = "this refusal may quote private instructions";
    save.answer
        .send(Outcome::Err(WireError::new(ErrorCode::Forbidden, raw)))
        .unwrap();
    let response = answer(&mut actor).await.into_reply();
    assert!(!format!("{response:?}").contains(raw));
    assert!(matches!(
        response,
        Some(Reply::Saved(Err(Problem::Refused(ErrorCode::Forbidden))))
    ));
}

#[tokio::test]
async fn only_the_private_method_supplies_editor_text_and_a_retired_receipt_cannot_show_it() {
    let mut actor = Actor::new("laptop").await;
    let settings = dispatch(&mut actor, Request::Read).await;
    assert_eq!(
        settings.call,
        Call::GetNodeSettings(GetNodeSettings::default())
    );
    let snapshot = serde_json::from_str(r#"{"park_after":{"kind":"never"}}"#).unwrap();
    settings
        .answer
        .send(Outcome::Ok(WireReply::GetNodeSettings(snapshot)))
        .unwrap();
    assert!(matches!(
        answer(&mut actor).await.into_reply(),
        Some(Reply::Settings(Ok(_)))
    ));

    let raw = " \nSynthetic instruction.\n ";
    for retire in [false, true] {
        let read = dispatch(&mut actor, Request::ReadPrompt).await;
        assert_eq!(
            read.call,
            Call::GetAppendSystemPrompt(GetAppendSystemPrompt::default())
        );
        read.answer
            .send(Outcome::Ok(WireReply::GetAppendSystemPrompt(
                raw.parse().unwrap(),
            )))
            .unwrap();
        let receipt = answer(&mut actor).await;
        assert!(!format!("{receipt:?}").contains("Synthetic instruction."));
        if retire {
            actor.retire().await;
            assert!(receipt.into_reply().is_none());
        } else {
            let Some(Reply::Prompt(Ok(kept))) = receipt.into_reply() else {
                panic!("expected the confirmed editor value");
            };
            assert_eq!(kept.text(), raw);
        }
    }
}

#[test]
fn an_unassigned_call_is_unsupported() {
    use vessel_client::CallError;
    assert_eq!(
        problem(RequestFailure::Call(CallError::UnassignedProtocol {
            method: vessel_proto::Method::NodeInfo,
        })),
        Problem::Refused(ErrorCode::Unsupported)
    );
}

#[tokio::test]
async fn recovery_read_asks_explicitly_and_keeps_the_default_off() {
    let mut actor = Actor::new("laptop").await;
    let read = dispatch(&mut actor, Request::ReadRecovery).await;
    assert_eq!(
        read.call,
        Call::GetNodeSettings(GetNodeSettings {
            include_restart_recovery: true
        })
    );
    read.answer
        .send(Outcome::Ok(WireReply::GetNodeSettings(recovery_snapshot())))
        .unwrap();
    assert!(matches!(
        answer(&mut actor).await.into_reply(),
        Some(Reply::Recovery(Ok(policy))) if policy == RestartRecovery::default()
    ));
}

#[tokio::test]
async fn recovery_cleanup_refusal_reads_back_saved_off_on_the_same_admission() {
    let mut actor = Actor::new("laptop").await;
    let patch = SetRestartRecovery {
        enabled: Some(false),
        prompt: None,
    };
    let save = dispatch(&mut actor, Request::SaveRecovery(patch.clone())).await;
    assert_eq!(
        save.call,
        Call::SetNodeSettings(SetNodeSettings {
            restart_recovery: Some(patch),
            ..SetNodeSettings::default()
        })
    );
    let sensitive = "synthetic private text in a remote failure";
    save.answer
        .send(Outcome::Err(WireError::new(ErrorCode::Internal, sensitive)))
        .unwrap();

    let read_back = actor.request().await;
    assert_eq!(
        read_back.call,
        Call::GetNodeSettings(GetNodeSettings {
            include_restart_recovery: true
        })
    );
    let mut settings = recovery_snapshot();
    settings.restart_recovery.prompt = "  Continue synthetic work.\n ".parse().unwrap();
    read_back
        .answer
        .send(Outcome::Ok(WireReply::GetNodeSettings(settings)))
        .unwrap();

    let result = answer(&mut actor).await.into_reply();
    let debug = format!("{result:?}");
    assert!(!debug.contains(sensitive));
    assert!(!debug.contains("Continue synthetic work"));
    let Some(Reply::RecoverySaved(Write::Refused {
        problem: Problem::Refused(ErrorCode::Internal),
        observed: Some(policy),
    })) = result
    else {
        panic!("expected original failure and the confirmed read-back");
    };
    assert!(!policy.enabled);
    assert_eq!(policy.prompt.as_str(), "  Continue synthetic work.\n ");
}

#[tokio::test]
async fn recovery_prompt_saves_only_that_field_and_returns_the_confirmed_policy() {
    let mut actor = Actor::new("laptop").await;
    let raw = "  Continue synthetic work.\n ";
    let patch = SetRestartRecovery {
        enabled: None,
        prompt: Some(raw.parse().unwrap()),
    };
    let save = dispatch(&mut actor, Request::SaveRecovery(patch.clone())).await;
    assert_eq!(
        save.call,
        Call::SetNodeSettings(SetNodeSettings {
            restart_recovery: Some(patch),
            ..SetNodeSettings::default()
        })
    );
    let mut settings = recovery_snapshot();
    settings.restart_recovery = RestartRecovery {
        enabled: true,
        prompt: raw.parse().unwrap(),
    };
    save.answer
        .send(Outcome::Ok(WireReply::SetNodeSettings(settings)))
        .unwrap();
    assert!(matches!(
        answer(&mut actor).await.into_reply(),
        Some(Reply::RecoverySaved(Write::Confirmed(policy)))
        if policy.enabled && policy.prompt.as_str() == raw
    ));
}

fn recovery_snapshot() -> vessel_proto::settings::NodeSettings {
    serde_json::from_str(r#"{"park_after":{"kind":"never"}}"#).unwrap()
}

#[tokio::test]
async fn terminal_hooks_read_and_toggle_only_the_selected_machines_policy() {
    let mut actor = Actor::new("laptop").await;
    let read = dispatch(&mut actor, Request::TerminalHooks(None)).await;
    assert_eq!(read.call, Call::GetNodeSettings(GetNodeSettings::default()));
    let mut confirmed = recovery_snapshot();
    confirmed.terminal_agent_hooks = false;
    read.answer
        .send(Outcome::Ok(WireReply::GetNodeSettings(confirmed.clone())))
        .unwrap();
    assert!(matches!(
        answer(&mut actor).await.into_reply(),
        Some(Reply::TerminalHooks(Ok(TerminalHooks::Disabled)))
    ));

    for enabled in [true, false] {
        let policy = TerminalHooks::from(enabled);
        let write = dispatch(&mut actor, Request::TerminalHooks(Some(policy))).await;
        assert_eq!(
            write.call,
            Call::SetNodeSettings(SetNodeSettings {
                terminal_agent_hooks: Some(enabled),
                ..SetNodeSettings::default()
            })
        );
        confirmed.terminal_agent_hooks = enabled;
        write
            .answer
            .send(Outcome::Ok(WireReply::SetNodeSettings(confirmed.clone())))
            .unwrap();
        assert!(matches!(
            answer(&mut actor).await.into_reply(),
            Some(Reply::TerminalHooks(Ok(saved))) if saved == policy
        ));

        let reload = dispatch(&mut actor, Request::TerminalHooks(None)).await;
        assert_eq!(
            reload.call,
            Call::GetNodeSettings(GetNodeSettings::default())
        );
        reload
            .answer
            .send(Outcome::Ok(WireReply::GetNodeSettings(confirmed.clone())))
            .unwrap();
        assert!(matches!(
            answer(&mut actor).await.into_reply(),
            Some(Reply::TerminalHooks(Ok(reloaded))) if reloaded == policy
        ));
    }
}
