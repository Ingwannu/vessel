//! A person-triggered retry uses only the selected saved route.

use super::fixtures::{Fixture, drain, name};
use crate::machines::{Answer, Ask, RetrySelected};
use crate::testing::phase;
use crate::{Command, Event};
use vessel_app_view::Reach;
use vessel_app_view::devices::Tickets;
use vessel_app_view::machine_book::Failure;

#[tokio::test]
async fn retry_selected_reads_only_the_original_saved_host() {
    let mut fixture = Fixture::new().await;
    let mut tickets = Tickets::default();
    let request = RetrySelected {
        machine: name("laptop"),
        ticket: tickets.next_ticket().unwrap(),
    };
    let other_context = fixture.state.clients["other"].context.clone();
    let selected_context = fixture.state.clients["laptop"].context.clone();
    phase(
        "selected host retry",
        fixture
            .state
            .handle(Command::Machines(Ask::RetrySelected(request.clone()))),
    )
    .await;
    let events = drain(&mut fixture.events);
    assert!(events.iter().any(|event| matches!(
        event, Event::Machines(Answer::Retried { request: answered, result: Ok(snapshot) })
            if answered == &request && snapshot.reach == Reach::Online
                && snapshot.connection_context().as_ref() == Some(&selected_context)
    )));
    assert!(fixture.state.selected_connection(&other_context).is_ok());
    assert!(fixture.other.calls.lock().unwrap().is_empty());

    // This saved WS entry has no token source. After its fixture admission
    // is retired, the ordinary connector refuses before opening a socket.
    fixture
        .state
        .closed_connection(&selected_context.tag())
        .await;
    let disconnected = RetrySelected {
        machine: request.machine,
        ticket: tickets.next_ticket().unwrap(),
    };
    phase(
        "retry the disconnected host without a token source",
        fixture
            .state
            .handle(Command::Machines(Ask::RetrySelected(disconnected.clone()))),
    )
    .await;
    assert!(drain(&mut fixture.events).iter().any(|event| matches!(
        event, Event::Machines(Answer::Retried { request, result: Ok(snapshot) })
            if request == &disconnected && matches!(snapshot.reach, Reach::Unreachable(_))
                && snapshot.connection_context().is_none()
    )));

    let missing = RetrySelected {
        machine: name("missing"),
        ticket: tickets.next_ticket().unwrap(),
    };
    phase(
        "saved alias no longer exists",
        fixture
            .state
            .handle(Command::Machines(Ask::RetrySelected(missing.clone()))),
    )
    .await;
    assert!(drain(&mut fixture.events).iter().any(|event| matches!(
        event, Event::Machines(Answer::Retried { request, result: Err(Failure::Missing) })
            if request == &missing
    )));
    assert!(fixture.other.calls.lock().unwrap().is_empty());
}
