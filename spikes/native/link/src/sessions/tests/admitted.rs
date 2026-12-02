//! The exact opener uses real `GetSession` and subscribe frames against
//! two aliases of one node, including retirement on both sides of lookup.

use tokio::sync::mpsc;
use vessel_app_view::connection::ConnectionContext;
use vessel_app_view::sessions::{NavigationTarget, NavigationTicket};
use vessel_proto::{Call, EventSeq, SessionId};

use super::{TEST_WAIT, connected, next, peer, state};
use crate::sessions::{Access, Answer, Ask, Failure};
use crate::{Event, State};

fn request(state: &mut State, context: ConnectionContext, session: SessionId) {
    state.session_navigation(Ask {
        ticket: NavigationTicket::FIRST,
        target: NavigationTarget::Admitted { context, session },
        cancel: None,
    });
}

fn add_alias(state: &mut State, host: &str, peer: &peer::Peer) {
    let entry = connected(state, host, peer.client.clone());
    assert!(state.clients.insert(host.to_owned(), entry).is_none());
}

async fn answer(events: &mut mpsc::Receiver<Event>) -> Answer {
    let Event::Sessions(answer) = next(events).await else {
        panic!("expected a navigation receipt");
    };
    assert_eq!(answer.ticket, NavigationTicket::FIRST);
    answer
}

async fn asked(peer: &mut peer::Peer) -> Call {
    tokio::time::timeout(TEST_WAIT, peer.calls.recv())
        .await
        .expect("the original peer must receive the request")
        .unwrap()
}

#[tokio::test]
async fn admitted_unlisted_session_opens_and_follows_the_original_alias() {
    let mut original = peer::connect(peer::Behavior::Accept).await;
    let mut other = peer::connect_as(peer::Behavior::Accept, original.client.node().id).await;
    let (mut state, mut events) = state(original.client.clone());
    add_alias(&mut state, "alternate", &other);
    let context = state.clients["renamed"].context.clone();
    let session = SessionId::random();

    // No session list/card is involved, and the other alias sorts first.
    request(&mut state, context, session);
    let (card, binding) = answer(&mut events)
        .await
        .result
        .unwrap()
        .into_open()
        .unwrap();
    assert_eq!(card.session, session);
    assert_eq!(card.machine, "renamed");
    assert!(matches!(asked(&mut original).await, Call::GetSession(ask) if ask.session == session));

    state.session_access(Access::Follow(binding));
    assert!(matches!(
        asked(&mut original).await, Call::Subscribe(ask) if ask.session == session && ask.from == EventSeq::ZERO
    ));
    assert!(matches!(
        next(&mut events).await, Event::Records { session: observed, records }
            if observed == session && records.first().is_some_and(|record| record.seq == EventSeq::ZERO)
    ));
    assert!(other.calls.try_recv().is_err());
}

#[tokio::test]
async fn admitted_epoch_retired_after_lookup_fences_the_receipt_and_dispatch() {
    let mut original = peer::connect(peer::Behavior::Accept).await;
    let node = original.client.node().id;
    let mut other = peer::connect_as(peer::Behavior::Accept, node).await;
    let mut replacement = peer::connect_as(peer::Behavior::Accept, node).await;
    let (mut state, mut events) = state(original.client.clone());
    add_alias(&mut state, "alternate", &other);
    let session = SessionId::random();
    let context = state.clients["renamed"].context.clone();
    request(&mut state, context.clone(), session);
    let located = answer(&mut events).await.result.unwrap();
    let (_, binding) = located.clone().into_open().unwrap();
    assert!(matches!(asked(&mut original).await, Call::GetSession(ask) if ask.session == session));

    assert!(binding.allows_connection(&context));
    assert!(!binding.allows_connection(&state.clients["alternate"].context));

    state.clients.remove("renamed").unwrap().retire();
    add_alias(&mut state, "renamed", &replacement);
    assert!(!binding.allows_connection(&context));
    assert!(!binding.allows_connection(&state.clients["renamed"].context));
    assert!(matches!(
        located.into_open(),
        Err(Failure::AdmissionUnavailable)
    ));
    state.session_access(Access::Follow(binding));
    let Event::SessionLost {
        session: observed,
        why,
    } = next(&mut events).await
    else {
        panic!("expected unavailable follow");
    };
    assert_eq!(observed, session);
    assert!(why.contains(&session.to_string()));
    request(&mut state, context, session);
    assert!(matches!(
        answer(&mut events).await.result,
        Err(Failure::AdmissionUnavailable)
    ));
    assert!(original.calls.try_recv().is_err());
    assert!(other.calls.try_recv().is_err());
    assert!(replacement.calls.try_recv().is_err());
}

#[tokio::test]
async fn admitted_epoch_retired_while_reading_refuses_without_trying_another_alias() {
    let mut original = peer::connect(peer::Behavior::Hold).await;
    let mut other = peer::connect_as(peer::Behavior::Accept, original.client.node().id).await;
    let (mut state, mut events) = state(original.client.clone());
    add_alias(&mut state, "alternate", &other);
    let context = state.clients["renamed"].context.clone();
    let session = SessionId::random();
    request(&mut state, context, session);
    assert!(matches!(asked(&mut original).await, Call::GetSession(ask) if ask.session == session));
    state.clients["renamed"].retire();
    assert!(matches!(
        answer(&mut events).await.result,
        Err(Failure::AdmissionUnavailable)
    ));
    assert!(other.calls.try_recv().is_err());
}

#[tokio::test]
async fn admitted_lookup_refuses_a_different_session_id() {
    let peer = peer::connect(peer::Behavior::WrongSession).await;
    let (mut state, mut events) = state(peer.client.clone());
    let context = state.clients["renamed"].context.clone();
    request(&mut state, context, SessionId::random());
    assert!(matches!(
        answer(&mut events).await.result,
        Err(Failure::WrongSession)
    ));
}
