//! Exercise the hidden, confirmed, waiting and refused settings states.

use super::*;
use crate::devices::Tickets;
use vessel_proto::ErrorCode;

fn on() -> RestartRecovery {
    RestartRecovery {
        enabled: true,
        prompt: "  정리한 작업부터 이어가세요.\n".parse().unwrap(),
    }
}

#[test]
fn the_explicit_read_gates_even_the_default_off_policy() {
    assert!(!supported(None));
    assert!(!supported(Some(ProtocolVersion::new(48))));
    assert!(supported(Some(ProtocolVersion::new(49))));

    let mut tickets = Tickets::default();
    let read = tickets.next_ticket().unwrap();
    let stale = tickets.next_ticket().unwrap();
    let mut unavailable = Page::reading(None);
    unavailable.read(read, Ok(RestartRecovery::default()));
    assert!(unavailable.policy().is_none());

    let mut page = Page::reading(Some(read));
    page.read(stale, Ok(on()));
    assert!(page.policy().is_none());
    page.read(read, Ok(RestartRecovery::default()));
    assert_eq!(page.policy(), Some(&RestartRecovery::default()));
    page.read(read, Ok(on()));
    assert_eq!(page.policy(), Some(&RestartRecovery::default()));
}

#[test]
fn a_refused_off_write_uses_readback_without_hiding_the_error() {
    let mut tickets = Tickets::default();
    let read = tickets.next_ticket().unwrap();
    let write = tickets.next_ticket().unwrap();
    let unrelated = tickets.next_ticket().unwrap();
    let original = on();
    let mut page = Page::reading(Some(read));
    page.read(read, Ok(original.clone()));
    assert_eq!(
        page.toggle(write),
        Some(SetRestartRecovery {
            enabled: Some(false),
            prompt: None
        })
    );
    assert!(page.saving());
    assert_eq!(page.policy(), Some(&original));
    assert!(page.toggle(unrelated).is_none());
    assert_eq!(
        page.written(unrelated, Write::Confirmed(RestartRecovery::default())),
        Settlement::Stale
    );
    assert!(page.saving());

    let off = RestartRecovery {
        enabled: false,
        ..original
    };
    let issue = Problem::Refused(ErrorCode::Internal);
    assert_eq!(
        page.written(
            write,
            Write::Refused {
                problem: issue,
                observed: Some(off.clone()),
            }
        ),
        Settlement::Refused
    );
    assert_eq!(page.policy(), Some(&off));
    assert_eq!(page.refused(), Some(issue));
    assert!(!page.saving());
}

#[test]
fn prompt_saves_preserve_the_switch_and_only_accept_a_valid_exact_change() {
    let mut tickets = Tickets::default();
    let read = tickets.next_ticket().unwrap();
    let write = tickets.next_ticket().unwrap();
    let mut page = Page::reading(Some(read));
    let original = on();
    page.read(read, Ok(original.clone()));
    let oversize = "가".repeat(vessel_proto::automation::AutomationText::PROMPT_MAX);
    for text in [original.prompt.as_str(), " \n ", "bad\0text", &oversize] {
        let draft = Draft::of(&original, text);
        assert!(!draft.changed());
        assert!(page.save(write, draft).is_none());
    }

    let raw = "  Continue the existing work.\t\n ";
    let patch = page.save(write, Draft::of(&original, raw)).unwrap();
    assert_eq!(patch.enabled, None);
    assert_eq!(patch.prompt.unwrap().as_str(), raw);
    assert!(page.saving());
    assert_eq!(page.policy(), Some(&original));
    let issue = Problem::Refused(ErrorCode::Forbidden);
    assert_eq!(
        page.written(
            write,
            Write::Refused {
                problem: issue,
                observed: None
            }
        ),
        Settlement::Refused
    );
    assert_eq!(page.policy(), Some(&original));
    assert_eq!(page.refused(), Some(issue));

    let retry = tickets.next_ticket().unwrap();
    assert!(page.save(retry, Draft::of(&original, raw)).is_some());
    let confirmed = RestartRecovery {
        prompt: raw.parse().unwrap(),
        ..original
    };
    assert_eq!(
        page.written(retry, Write::Confirmed(confirmed.clone())),
        Settlement::Confirmed
    );
    assert_eq!(page.policy(), Some(&confirmed));
    assert!(!Draft::of(&confirmed, raw).changed());
}

#[test]
fn a_lost_prompt_receipt_can_confirm_the_draft_without_closing_the_editor() {
    let mut tickets = Tickets::default();
    let read = tickets.next_ticket().unwrap();
    let write = tickets.next_ticket().unwrap();
    let mut page = Page::reading(Some(read));
    let original = on();
    page.read(read, Ok(original.clone()));

    let raw = "  Already saved by the node.\n";
    assert!(page.save(write, Draft::of(&original, raw)).is_some());
    let observed = RestartRecovery {
        prompt: raw.parse().unwrap(),
        ..original
    };
    let problem = Problem::Refused(ErrorCode::Unavailable);
    assert_eq!(
        page.written(
            write,
            Write::Refused {
                problem,
                observed: Some(observed)
            }
        ),
        Settlement::Refused
    );
    assert_eq!(page.refused(), Some(problem));
    assert!(!Draft::of(page.policy().unwrap(), raw).changed());
}

#[test]
fn recovery_draft_debug_redacts_pending_prompt() {
    let draft = Draft::of(&RestartRecovery::default(), "synthetic sensitive text");
    assert!(draft.changed());
    assert_eq!(format!("{draft:?}"), "Draft::Changed(<redacted>)");
}
