//! Revalidate the chat's recorded checkout before looking at a forge and
//! again before accepting its response. Share a provider read by canonical
//! URL and authorized checkout identity on each pass, and hold each chat's own digest until admitted.

use std::collections::{HashMap, hash_map};
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio_util::sync::CancellationToken;
use vessel_forge::ForgeError;
use vessel_forge::change_watch::{GitLabWatchBinding, WatchSnapshot, WatchTarget, WatchUpdate};
use vessel_proto::forge::{ForgeKind, ForgeUrl, RepoRef};
use vessel_proto::workspace::{SessionPlace, WorkspaceRoot};
use vessel_proto::{ChangeWatchId, ErrorCode, SessionId, SessionMode, WireError};

use super::{ChangeWatches, status_of, text, unsupported};

const REFRESH: Duration = Duration::from_secs(30);
const DELIVERY: Duration = Duration::from_secs(2);

#[derive(Debug)]
struct Job {
    id: ChangeWatchId,
    session: SessionId,
    root: WorkspaceRoot,
    target: WatchTarget,
    binding: Option<GitLabWatchBinding>,
}

impl ChangeWatches {
    pub(super) async fn authorized_target(
        &self,
        session: SessionId,
        url: &ForgeUrl,
    ) -> Result<(WorkspaceRoot, WatchTarget), WireError> {
        if self.sessions.live(session).is_none() {
            return Err(WireError::new(
                ErrorCode::NotFound,
                "the calling chat is no longer active",
            ));
        }
        let (root, repo) = self.authorized_repo(session).await?;
        let target = WatchTarget::resolve(&repo, url).ok_or_else(|| {
            WireError::new(
                ErrorCode::Forbidden,
                "the URL must name a pull request in the chat's checkout",
            )
        })?;
        Ok((root, target))
    }

    async fn authorized_repo(
        &self,
        session: SessionId,
    ) -> Result<(WorkspaceRoot, RepoRef), WireError> {
        let info = self
            .sessions
            .get(session)
            .await
            .map_err(|error| error.to_wire())?;
        if info.marks.archived_at.is_some()
            || !matches!(info.spec.mode, SessionMode::Structured { .. })
        {
            return Err(WireError::new(
                ErrorCode::Forbidden,
                "the chat cannot receive change-request updates",
            ));
        }
        let root = match info.spec.place.as_deref() {
            Some(SessionPlace::Project { project, .. }) => {
                WorkspaceRoot::Project { project: *project }
            }
            Some(SessionPlace::Worktree { worktree }) => WorkspaceRoot::Worktree {
                worktree: *worktree,
            },
            None => return Err(unsupported()),
        };
        let mut repo = self
            .workspaces
            .change_watch_repo(root)
            .await
            .map_err(|error| error.wire())?
            .ok_or_else(unsupported)?;
        if self
            .hosts
            .gitlab_watch
            .as_ref()
            .is_some_and(|provider| provider.matches_host(&repo.host))
        {
            repo.kind = ForgeKind::Gitlab;
        } else if !self.hosts.knows_change_watch_host(&repo.host) {
            return Err(unsupported());
        }
        Ok((root, repo))
    }

    pub(super) async fn snapshot(
        &self,
        target: &WatchTarget,
        expected: Option<GitLabWatchBinding>,
    ) -> Result<WatchSnapshot, ForgeError> {
        match target.repo().kind {
            ForgeKind::Github => {
                let provider = self.hosts.forge().ok_or(ForgeError::Down)?;
                target.snapshot(provider.as_ref()).await
            }
            ForgeKind::Gitlab => {
                let provider = self.hosts.gitlab_watch.as_ref().ok_or(ForgeError::Down)?;
                provider.snapshot(target, expected).await
            }
            ForgeKind::Unknown => Err(ForgeError::Down),
        }
    }

    pub(in crate::forge) async fn run(self: Arc<Self>, stop: CancellationToken) {
        tokio::join!(self.refresh_loop(&stop), self.delivery_loop(&stop));
    }

    async fn refresh_loop(&self, stop: &CancellationToken) {
        let mut refresh = tokio::time::interval(REFRESH);
        refresh.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            tokio::select! {
                () = stop.cancelled() => return,
                _tick = refresh.tick() => {}
            }
            let result = tokio::select! {
                () = stop.cancelled() => return,
                result = self.refresh() => result,
            };
            if let Err(error) = result {
                tracing::debug!(code = ?error.code, "change-request refresh deferred");
            }
        }
    }

    async fn delivery_loop(&self, stop: &CancellationToken) {
        let mut delivery = tokio::time::interval(DELIVERY);
        delivery.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            tokio::select! {
                () = stop.cancelled() => return,
                _tick = delivery.tick() => {}
            }
            // Finish an admission already sent to the session actor. A
            // cancelled wait could lose its ack and replay an accepted turn.
            if let Err(error) = self.deliver().await {
                tracing::debug!(code = ?error.code, "change-request delivery deferred");
            }
        }
    }

    async fn jobs(&self, refresh: bool) -> Result<Vec<Job>, WireError> {
        let now = Instant::now();
        let book = self.book().await?.lock().await;
        Ok(book
            .iter()
            .filter(|(_, entry)| {
                if refresh {
                    entry.watch.monitor().is_some()
                } else {
                    entry.watch.ready_digest(now).is_some()
                }
            })
            .map(|(&id, entry)| Job {
                id,
                session: entry.session,
                root: entry.root,
                target: entry.watch.target().clone(),
                binding: entry.watch.binding(),
            })
            .collect())
    }

    async fn current(&self, job: &Job) -> Result<bool, WireError> {
        if !self.book().await?.lock().await.contains_key(&job.id) {
            return Ok(false);
        }
        match self.authorized_repo(job.session).await {
            Ok((root, repo)) if root == job.root && &repo == job.target.repo() => Ok(true),
            Err(error) if matches!(error.code, ErrorCode::Unavailable | ErrorCode::Internal) => {
                self.stale(job.id).await?;
                Ok(false)
            }
            Ok(_) | Err(_) => {
                let _stopped = self.stop_exact(job.session, job.id).await?;
                Ok(false)
            }
        }
    }

    async fn stale(&self, id: ChangeWatchId) -> Result<(), WireError> {
        if let Some(entry) = self.book().await?.lock().await.get_mut(&id) {
            if !entry.stale {
                self.changes.send_replace(());
            }
            entry.stale = true;
        }
        Ok(())
    }

    async fn refresh(&self) -> Result<(), WireError> {
        let mut snapshots = HashMap::new();
        for job in self.jobs(true).await? {
            if !self.current(&job).await? {
                continue;
            }
            let snapshot = match snapshots.entry((job.target.clone(), job.binding)) {
                hash_map::Entry::Occupied(entry) => entry.into_mut(),
                hash_map::Entry::Vacant(entry) => {
                    let read = self
                        .snapshot(&job.target, job.binding)
                        .await
                        .ok()
                        .map(Arc::new);
                    entry.insert(read)
                }
            };
            let Some(snapshot) = snapshot.as_ref().map(Arc::clone) else {
                self.stale(job.id).await?;
                continue;
            };
            if !self.current(&job).await? {
                continue;
            }
            let Some(admission) = self.admission(job.session, job.id).await? else {
                continue;
            };
            let _admission = admission.lock().await;
            self.update(move |book| {
                if let Some(entry) = book.get_mut(&job.id) {
                    let update = entry.watch.observe(job.id, &snapshot, Instant::now());
                    entry.stale = update != WatchUpdate::Applied;
                    if update == WatchUpdate::Applied {
                        entry.latest =
                            status_of(&job.target, &snapshot, entry.watch.monitor().is_some());
                    }
                }
                Ok(())
            })
            .await?;
        }
        Ok(())
    }

    async fn deliver(&self) -> Result<(), WireError> {
        for job in self.jobs(false).await? {
            let Some(handle) = self.sessions.live(job.session) else {
                continue;
            };
            if !self.current(&job).await? {
                continue;
            }
            let Some(admission) = self.admission(job.session, job.id).await? else {
                continue;
            };
            let _admission = admission.lock().await;
            if handle.info().marks.archived_at.is_some() {
                continue;
            }
            let content = {
                let book = self.book().await?.lock().await;
                let Some(entry) = book.get(&job.id).filter(|entry| !entry.stale) else {
                    continue;
                };
                let Some((events, omitted)) = entry.watch.ready_digest(Instant::now()) else {
                    continue;
                };
                text::digest(job.target.url(), events, omitted)
            };
            // The per-watch permit orders Stop and refresh with the actor's
            // acceptance without holding the whole registry. A busy actor
            // returns false and queues nothing.
            let accepted = handle.offer_background_prompt(content).await;
            if matches!(accepted, Ok(true)) {
                let mut book = self.book().await?.lock().await;
                let retire = book.get_mut(&job.id).is_some_and(|entry| {
                    entry.watch.digest_admitted();
                    entry.watch.monitor().is_none()
                });
                if retire {
                    drop(book.remove(&job.id));
                }
            }
        }
        Ok(())
    }
}

pub(super) fn provider_error(error: &ForgeError) -> WireError {
    let code = match error {
        ForgeError::NotFound => ErrorCode::NotFound,
        ForgeError::SignedOut { .. } | ForgeError::Refused { .. } => ErrorCode::Forbidden,
        ForgeError::RateLimited { .. }
        | ForgeError::Unreachable(_)
        | ForgeError::Down
        | ForgeError::Server { .. }
        | ForgeError::Unexpected { .. }
        | ForgeError::Busy => ErrorCode::Unavailable,
    };
    WireError::new(code, error.to_string())
}
