//! One bounded navigation task waits for authenticated connection snapshots.
//! A watch channel coalesces reconnects; superseding requests cancel the old read.

use super::{Answer, Ask, Failure, Located, access::Admission};
use crate::connections::{RequestFailure, SelectedConnection};
use crate::{Event, State};
use std::future::{Future, pending};
use std::{sync::Arc, time::Duration};
use tokio::sync::{mpsc, oneshot, watch};
use vessel_app_view::Card;
use vessel_app_view::connection::ConnectionContext;
use vessel_app_view::machine_book::Name;
use vessel_app_view::sessions::{NavigationTarget, NavigationTicket, SessionAddress};
use vessel_client::NodeClient;
use vessel_proto::{ErrorCode, GetSession, SessionId};

/// Includes connection readiness and the metadata read, not one budget per retry.
pub(super) const LOOKUP_DEADLINE: Duration = Duration::from_secs(10);
#[derive(Clone, Debug)]
struct Connection {
    host: Name,
    client: NodeClient,
}
type Snapshot = Result<Arc<[Connection]>, Failure>;

/// Generic addresses can wait for their node. An exact admission cannot.
enum Discovery {
    Address(SessionAddress),
    Host { host: Name, session: SessionId },
}

/// One latest request per window; dropping the link aborts its metadata read.
#[derive(Debug)]
pub(crate) struct Hub {
    connections: watch::Sender<Snapshot>,
    active: Option<tokio::task::JoinHandle<()>>,
}
impl Default for Hub {
    fn default() -> Self {
        let (connections, _receiver) = watch::channel::<Snapshot>(Ok(Arc::from([])));
        Self {
            connections,
            active: None,
        }
    }
}
impl Drop for Hub {
    fn drop(&mut self) {
        if let Some(task) = self.active.take() {
            task.abort();
        }
    }
}
impl Hub {
    fn publish(&self, snapshot: Snapshot) {
        drop(self.connections.send_replace(snapshot));
    }
    fn request(
        &mut self,
        ticket: NavigationTicket,
        events: mpsc::Sender<Event>,
        cancel: Option<oneshot::Receiver<()>>,
        lookup: impl Future<Output = Result<Located, Failure>> + Send + 'static,
    ) {
        if let Some(task) = self.active.take() {
            task.abort();
        }
        self.active = Some(tokio::spawn(async move {
            tokio::select! {
                biased;
                () = async {
                    if let Some(cancel) = cancel {
                        let _closed = cancel.await;
                    } else {
                        pending::<()>().await;
                    }
                } => {},
                () = async {
                    let result = tokio::time::timeout(LOOKUP_DEADLINE, lookup)
                        .await
                        .unwrap_or(Err(Failure::TimedOut));
                    let _closed = events.send(Event::Sessions(Answer { ticket, result })).await;
                } => {},
            }
        }));
    }
}
impl State {
    /// Called after a fleet refresh and immediately when reload discards clients.
    pub(crate) fn session_connections_changed(&self) {
        let snapshot = self
            .clients
            .iter()
            .map(|(host, connected)| {
                Name::parse(host)
                    .map(|host| Connection {
                        host,
                        client: connected.client.clone(),
                    })
                    .map_err(|_invalid| Failure::InvalidHost)
            })
            .collect::<Result<Vec<_>, _>>()
            .map(|mut connections| {
                connections.sort_by(|one, two| one.host.cmp(&two.host));
                Arc::from(connections)
            });
        self.session_navigation.publish(snapshot);
    }
    /// Use the same ticket/deadline owner for a discovery or an admitted lookup.
    pub(crate) fn session_navigation(&mut self, ask: Ask) {
        let events = self.events.clone();
        let discover = match ask.target {
            NavigationTarget::Address(address) => Discovery::Address(address),
            NavigationTarget::Host { host, session } => Discovery::Host { host, session },
            NavigationTarget::Admitted { context, session } => {
                let selected = self.selected_connection(&context);
                self.session_navigation
                    .request(ask.ticket, events, ask.cancel, async move {
                        let selected =
                            selected.map_err(|_retired| Failure::AdmissionUnavailable)?;
                        locate_admitted(selected, context, session).await
                    });
                return;
            }
        };
        self.session_connections_changed();
        let receiver = self.session_navigation.connections.subscribe();
        self.session_navigation
            .request(ask.ticket, events, ask.cancel, async move {
                locate(&discover, receiver).await
            });
    }
}

fn selected(snapshot: &Snapshot, target: &Discovery) -> Result<Option<Connection>, Failure> {
    let connections = snapshot.as_ref().map_err(|failure| *failure)?;
    Ok(connections
        .iter()
        .find(|connection| match target {
            Discovery::Address(address) => connection.client.node().id == address.node,
            Discovery::Host { host, .. } => connection.host == *host,
        })
        .cloned())
}
async fn locate(
    target: &Discovery,
    mut receiver: watch::Receiver<Snapshot>,
) -> Result<Located, Failure> {
    loop {
        // Release the watch borrow before network IO or waiting for a reconnect.
        let connection = selected(&receiver.borrow_and_update(), target)?;
        if let Some(connection) = connection {
            let session = match target {
                Discovery::Address(address) => address.session,
                Discovery::Host { session, .. } => *session,
            };
            match connection.client.session(session).await {
                Ok(info) if info.id == session => {
                    // A rename/replacement can arrive while the read is in flight.
                    // Bind the result to the latest authenticated name for this node.
                    let Some(current) = selected(&receiver.borrow(), target)? else {
                        continue;
                    };
                    if current.client.node().id != connection.client.node().id {
                        return Err(Failure::Offline);
                    }
                    return Ok(Located {
                        address: SessionAddress {
                            node: connection.client.node().id,
                            session,
                        },
                        card: Card::from_session(current.host.as_str(), &info),
                        host: current.host,
                        original: None,
                    });
                }
                Ok(_) => return Err(Failure::WrongSession),
                Err(error) => {
                    if let Some(code) = error.code() {
                        return Err(Failure::Refused(code));
                    }
                    // A transport loss waits for the next authenticated connection;
                    // metadata reads are safe to reissue under the original deadline.
                }
            }
        } else if matches!(target, Discovery::Host { .. }) {
            // An offline alias has no stable identity to bind a future replacement to.
            return Err(Failure::Offline);
        }
        receiver
            .changed()
            .await
            .map_err(|_closed| Failure::Offline)?;
    }
}

async fn locate_admitted(
    selected: SelectedConnection,
    context: ConnectionContext,
    session: SessionId,
) -> Result<Located, Failure> {
    let host = Name::parse(context.machine().as_str()).map_err(|_invalid| Failure::InvalidHost)?;
    let guard = selected.delivery_guard();
    let info = selected
        .call(GetSession { session })
        .await
        .map_err(|error| match error {
            RequestFailure::Refused(_) => Failure::AdmissionUnavailable,
            RequestFailure::Call(error) => {
                Failure::Refused(error.code().unwrap_or(ErrorCode::Unavailable))
            }
        })?;
    if info.id != session {
        return Err(Failure::WrongSession);
    }
    let card = Card::from_session(host.as_str(), &info);
    // This path opens recorded chats. Terminal replay has its own navigation
    // owner and would need its own exact-admission stream.
    if !card.structured {
        return Err(Failure::Refused(ErrorCode::Unsupported));
    }
    Ok(Located {
        address: SessionAddress {
            node: context.node(),
            session,
        },
        card,
        host,
        original: Some(Admission {
            context,
            guard,
            session,
        }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn dropping_the_visit_aborts_an_in_flight_lookup_without_an_answer() {
        let mut hub = Hub::default();
        let (events, mut received) = mpsc::channel(1);
        let (cancel, cancelled) = oneshot::channel();
        let (started, started_rx) = oneshot::channel();
        hub.request(
            NavigationTicket::FIRST,
            events,
            Some(cancelled),
            async move {
                started.send(()).unwrap();
                pending().await
            },
        );
        tokio::time::timeout(LOOKUP_DEADLINE, started_rx)
            .await
            .unwrap()
            .unwrap();
        drop(cancel);
        tokio::time::timeout(LOOKUP_DEADLINE, hub.active.take().unwrap())
            .await
            .unwrap()
            .unwrap();
        assert!(received.try_recv().is_err());
    }
}
