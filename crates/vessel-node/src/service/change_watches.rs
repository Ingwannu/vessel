//! Agent subscription uses the authenticated local agent identity. A
//! person with read/operate on this node sees/stops its chat's monitors.

use std::time::Duration;

use vessel_proto::forge::{
    BackgroundWork, ListBackgroundWork, StartChangeWatch, StopBackgroundWork, StopOwnChangeWatch,
    WatchStarted, WatchStopped,
};
use vessel_proto::{ErrorCode, SessionId, WireError};

use super::{Connection, NodeService, wire};
use crate::principal::Principal;
use crate::waits::Waiter;

const WAIT_SECONDS: u32 = 20;

impl NodeService {
    pub(crate) async fn start_change_watch(
        &self,
        connection: &Connection,
        request: StartChangeWatch,
    ) -> Result<WatchStarted, WireError> {
        let session = own_agent(connection.principal())?;
        self.forges
            .change_watches
            .start(session, &request.url)
            .await
    }

    pub(crate) async fn stop_own_change_watch(
        &self,
        connection: &Connection,
        request: StopOwnChangeWatch,
    ) -> Result<WatchStopped, WireError> {
        let session = own_agent(connection.principal())?;
        self.forges
            .change_watches
            .stop_url(session, request.url)
            .await
    }

    pub(crate) async fn list_background_work(
        &self,
        connection: &Connection,
        request: ListBackgroundWork,
    ) -> Result<BackgroundWork, WireError> {
        let principal = connection.principal();
        if principal.agent().is_some() && own_agent(principal)? != request.session {
            return Err(forbidden());
        }
        if request
            .known
            .as_ref()
            .is_some_and(|known| known.len() > crate::forge::MAX_CHANGE_MONITORS)
        {
            return Err(WireError::new(
                ErrorCode::InvalidRequest,
                "too many known monitor rows",
            ));
        }
        let mut changes = self.forges.change_watches.changes();
        let visible = self.background_work_for(request.session).await?;
        let Some(known) = request
            .known
            .filter(|known| known.as_slice() == visible.monitors.as_slice())
        else {
            return Ok(visible);
        };
        if matches!(principal, Principal::Delegated { .. }) {
            return Ok(visible);
        }
        let here = self.links.node();
        let shares = Waiter::of(principal, here).shares(here);
        let mut wait = Some(WAIT_SECONDS);
        let Some(_slot) = self.wait_slot(connection, shares, &mut wait) else {
            return Ok(visible);
        };
        let next_visible = async {
            while changes.changed().await.is_ok() {
                let visible = self.background_work_for(request.session).await?;
                if visible.monitors != known {
                    return Ok(visible);
                }
            }
            self.background_work_for(request.session).await
        };
        match tokio::time::timeout(Duration::from_secs(u64::from(WAIT_SECONDS)), next_visible).await
        {
            Ok(result) => result,
            Err(_) => self.background_work_for(request.session).await,
        }
    }

    async fn background_work_for(&self, session: SessionId) -> Result<BackgroundWork, WireError> {
        let session = self
            .sessions
            .get(session)
            .await
            .map_err(|error| wire(&error))?;
        if session.marks.archived_at.is_some() {
            return Ok(BackgroundWork {
                monitors: Vec::new(),
            });
        }
        self.forges.change_watches.list(session.id).await
    }

    pub(crate) async fn stop_background_work(
        &self,
        connection: &Connection,
        request: StopBackgroundWork,
    ) -> Result<WatchStopped, WireError> {
        if connection.principal().agent().is_some() {
            return Err(forbidden());
        }
        self.forges
            .change_watches
            .stop_exact(request.session, request.watch)
            .await
    }
}

fn own_agent(principal: &Principal) -> Result<SessionId, WireError> {
    match principal {
        Principal::Agent { session, .. } => Ok(*session),
        Principal::Owner | Principal::Device { .. } | Principal::Delegated { .. } => {
            Err(forbidden())
        }
    }
}

fn forbidden() -> WireError {
    WireError::new(
        ErrorCode::Forbidden,
        "this call needs the owning local agent or a person's chat control",
    )
}
