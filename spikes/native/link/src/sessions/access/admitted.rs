//! Dispatch exact opens and passive hydration through the original selected
//! client. Legacy node-address bindings continue through the ordinary path.

use tokio::sync::mpsc;
use vessel_proto::conversation::GetConversation;
use vessel_proto::{EventSeq, GetSession, SessionId};

use super::{Access, Read, unavailable};
use crate::connections::{RequestFailure, SelectedConnection, SendFailure};
use crate::{ActAnswer, ActFailed, Acted, Event, State};

impl State {
    pub(super) fn session_access_admitted(&mut self, access: Access, selected: SelectedConnection) {
        let events = self.events.clone();
        match access {
            Access::Read { binding, read } => {
                drop(tokio::spawn(async move {
                    let session = binding.address.session;
                    let result = hydrate(&selected, session, read).await;
                    let _closed = events
                        .send(Event::Acted(ActAnswer {
                            terminal: None,
                            machine: binding.host.as_str().to_owned(),
                            session,
                            kind: read.act().kind(),
                            result,
                        }))
                        .await;
                }));
            }
            Access::Follow(binding) => {
                if let Some(earlier) = self.follow.take() {
                    earlier.abort();
                }
                self.follow_machine = Some(binding.host.as_str().to_owned());
                self.follow = Some(tokio::spawn(follow(
                    selected,
                    binding.address.session,
                    events,
                )));
            }
        }
    }
}

async fn hydrate(
    selected: &SelectedConnection,
    session: SessionId,
    read: Read,
) -> Result<Acted, ActFailed> {
    match read {
        Read::Info => selected
            .call(GetSession { session })
            .await
            .and_then(|info| {
                if info.id == session {
                    Ok(Acted::Session(Box::new(info)))
                } else {
                    Err(vessel_app_view::connection::Refusal::Changed.into())
                }
            }),
        Read::Conversation => selected
            .call(GetConversation { session })
            .await
            .map(|info| Acted::Conversation(Box::new(info))),
    }
    .map_err(|error| failure(session, error))
}

fn failure(session: SessionId, error: RequestFailure) -> ActFailed {
    match error {
        RequestFailure::Refused(_) => unavailable(session),
        RequestFailure::Call(error) => ActFailed {
            code: error.code(),
            message: format!("The host could not read session {session}"),
        },
    }
}

async fn follow(selected: SelectedConnection, session: SessionId, events: mpsc::Sender<Event>) {
    let why = match selected.follow_session(session, EventSeq::ZERO).await {
        Ok(mut stream) if stream.info().is_ok_and(|info| info.id == session) => loop {
            let event = match stream.next().await {
                Ok(Some(Ok(record))) => Event::Records {
                    session,
                    records: vec![record],
                },
                Ok(Some(Err(error))) => break error.to_string(),
                Ok(None) => return,
                Err(_retired) => break unavailable(session).message,
            };
            match selected.send_guarded(&events, event).await {
                Ok(()) => {}
                Err(SendFailure::ReceiverClosed) => return,
                Err(SendFailure::Refused(_)) => break unavailable(session).message,
            }
        },
        Ok(_wrong_session) => unavailable(session).message,
        Err(error) => failure(session, error).message,
    };
    let _closed = events.send(Event::SessionLost { session, why }).await;
}
