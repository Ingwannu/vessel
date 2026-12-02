use super::{AgentStateBucket, SessionAttention};
use crate::inbox::InboxCount;
use crate::{
    Activity, DisplayStatus, HarnessKind, KanbanColumn, ProtocolVersion, Reply, SessionBoard,
    SessionId, SessionInfo, SessionMode, SessionSpec, SessionStatus,
};
use chrono::DateTime;

fn session() -> SessionInfo {
    SessionInfo::new(
        SessionId::random(),
        SessionSpec::new(
            HarnessKind::ClaudeCode,
            SessionMode::Structured {
                model: None,
                resume: None,
                options: Vec::new(),
            },
        ),
        DateTime::UNIX_EPOCH,
    )
}

#[test]
fn inbox_and_lifecycle_precede_forge_display_and_read_state() {
    use AgentStateBucket::{Done, Failed, NeedsInput, Review, Working};

    let mut info = session();
    let mut facts = SessionAttention {
        session: info.id,
        unread: InboxCount::new(0),
        explicit_unread: false,
        waiting: InboxCount::new(0),
        failed: InboxCount::new(0),
    };
    assert_eq!(AgentStateBucket::of(&info, facts), Done);
    assert_eq!(Done.list_priority(&info.status), 3);
    info.status = SessionStatus::Running;
    info.board = Some(SessionBoard::new(
        KanbanColumn::Building,
        DisplayStatus::CiFailing,
        Activity::Idle,
        DateTime::UNIX_EPOCH,
    ));
    assert_eq!(AgentStateBucket::of(&info, facts), Done);
    facts.explicit_unread = true;
    assert_eq!(AgentStateBucket::of(&info, facts), Review);
    assert_eq!(Review.list_priority(&info.status), 4);
    info.board.as_mut().unwrap().activity = Activity::Active;
    assert_eq!(AgentStateBucket::of(&info, facts), Working);
    assert_eq!(Working.list_priority(&info.status), 2);
    facts.failed = InboxCount::new(1);
    assert_eq!(AgentStateBucket::of(&info, facts), Failed);
    facts.waiting = InboxCount::new(1);
    assert_eq!(AgentStateBucket::of(&info, facts), NeedsInput);
    assert_eq!(NeedsInput.list_priority(&info.status), 0);
    assert_eq!(Failed.list_priority(&info.status), 1);
    assert!(Working < Review, "the collapsed badge must still show work");
    facts.waiting = InboxCount::new(0);
    facts.failed = InboxCount::new(0);
    info.status = SessionStatus::failed("fixture startup failure");
    assert_eq!(AgentStateBucket::of(&info, facts), Failed);
}

#[test]
fn session_bucket_is_optional_and_older_peer_replies_omit_it() {
    let mut info = session();
    let legacy = serde_json::to_value(&info).unwrap();
    assert!(legacy.get("state_bucket").is_none());
    assert_eq!(
        serde_json::from_value::<SessionInfo>(legacy)
            .unwrap()
            .state_bucket,
        None
    );

    info.state_bucket = Some(AgentStateBucket::Review);
    let smallest_peer = crate::notifications::ATTENTION_NOTIFICATIONS_PROTOCOL.unwrap();
    for reply in [
        Reply::GetSession(info.clone()),
        Reply::ListSessions(vec![info]),
    ] {
        let older = reply.for_protocol(ProtocolVersion::new(46)).unwrap();
        assert!(
            !serde_json::to_string(&older)
                .unwrap()
                .contains("state_bucket")
        );
        let current = reply.for_protocol(smallest_peer).unwrap_or(reply);
        assert!(
            serde_json::to_string(&current)
                .unwrap()
                .contains(r#""state_bucket":"review""#)
        );
    }
}
