use super::*;
use crate::devices::Tickets;
use vessel_proto::ErrorCode;
use vessel_proto::automation::AutomationText;

const RAW: &str = " \nSynthetic instruction.\t\r\n ";

fn form() -> Form {
    Form::new(SavedPrompt::from_wire(&RAW.parse().unwrap()).unwrap())
}

#[test]
fn exact_text_is_used_for_dirty_check_and_reset_without_debug_exposure() {
    let mut form = form();
    assert_eq!(form.kept(), RAW);
    assert!(!format!("{form:?}").contains("Synthetic instruction."));
    form.edit(RAW);
    assert!(!form.can_save());
    assert!(!form.can_reset());
    form.edit(RAW.trim());
    assert!(form.can_save());
    assert_eq!(form.reset(), Some(RAW));
    assert!(!form.can_save());
}

#[test]
fn invalid_drafts_can_be_reset_but_never_written() {
    let mut form = form();
    let ticket = Tickets::default().next_ticket().unwrap();
    let oversized = "가".repeat(AutomationText::PROMPT_MAX);
    for text in ["bad\0text", &oversized] {
        form.edit(text);
        assert!(form.invalid());
        assert!(!form.can_save());
        assert_eq!(form.save(ticket), None);
        assert_eq!(form.reset(), Some(RAW));
    }
}

#[test]
fn clear_is_explicit_and_a_failed_save_can_retry_the_same_draft() {
    let mut tickets = Tickets::default();
    let first = tickets.next_ticket().unwrap();
    let second = tickets.next_ticket().unwrap();
    let mut form = form();
    form.edit("");
    assert_eq!(form.save(first), Some(AppendSystemPrompt::default()));
    assert!(form.saving());
    assert_eq!(form.reset(), None);
    assert_eq!(form.save(second), None);
    assert!(!form.answered(second, Ok(())));
    assert!(form.saving());
    let forbidden = Problem::Refused(ErrorCode::Forbidden);
    assert!(!form.answered(first, Err(forbidden)));
    assert_eq!(form.refused(), Some(forbidden));
    assert!(form.can_save());
    assert_eq!(form.save(second), Some(AppendSystemPrompt::default()));
    assert!(!form.answered(first, Ok(())));
    assert!(form.answered(second, Ok(())));
}
