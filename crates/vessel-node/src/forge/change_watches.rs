//! The node owns explicit watch generations, atomically persisted baselines
//! and the pending batches a person can withdraw. PR branch cards remain
//! the independent branch watcher's concern.

mod lifetime;
mod text;

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Read as _};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::Utc;
use serde::{Deserialize, Serialize};
use tokio::sync::{Mutex, OnceCell, watch};
use vessel_forge::change_watch::{ChangeWatch, WatchCheckpoint, WatchSnapshot, WatchTarget};
use vessel_proto::forge::{
    BackgroundMonitor, BackgroundWork, ForgeUrl, WatchStarted, WatchStopped,
};
use vessel_proto::workspace::WorkspaceRoot;
use vessel_proto::{ChangeWatchId, ErrorCode, SessionId, WireError};

use super::hosts::Hosts;
use crate::sessions::Sessions;
use crate::workspace::Workspaces;

const MAX_WATCHES: usize = 32;
pub(crate) const MAX_PER_CHAT: usize = 4;
const MAX_FILE: u64 = 16 * 1024 * 1024;

#[derive(Debug)]
pub(crate) struct ChangeWatches {
    path: PathBuf,
    book: OnceCell<Arc<Mutex<Book>>>,
    changes: watch::Sender<()>,
    hosts: Arc<Hosts>,
    sessions: Arc<Sessions>,
    workspaces: Arc<Workspaces>,
}

type Book = BTreeMap<ChangeWatchId, Entry>;

#[derive(Debug, Clone)]
struct Entry {
    session: SessionId,
    root: WorkspaceRoot,
    watch: ChangeWatch,
    stale: bool,
    latest: WatchStarted,
    // Held across actor admission only for this watch. Other chats can
    // still read or stop while this one is waking its agent.
    admission: Arc<Mutex<()>>,
}

impl Entry {
    fn matches(&self, session: SessionId, root: WorkspaceRoot, target: &WatchTarget) -> bool {
        self.session == session
            && self.root == root
            && self.watch.target() == target
            && self.watch.monitor().is_some()
    }
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Saved {
    id: ChangeWatchId,
    session: SessionId,
    root: WorkspaceRoot,
    checkpoint: WatchCheckpoint,
    latest: WatchStarted,
}

impl ChangeWatches {
    pub(super) fn new(
        data: &Path,
        hosts: Arc<Hosts>,
        sessions: Arc<Sessions>,
        workspaces: Arc<Workspaces>,
    ) -> Self {
        Self {
            path: data.join("change-request-watches.json"),
            book: OnceCell::new(),
            changes: watch::Sender::new(()),
            hosts,
            sessions,
            workspaces,
        }
    }

    async fn book(&self) -> Result<&Arc<Mutex<Book>>, WireError> {
        self.book
            .get_or_try_init(|| async {
                let path = self.path.clone();
                tokio::task::spawn_blocking(move || load(&path))
                    .await
                    .map_err(|_task| persistence_error())?
                    .map(|book| Arc::new(Mutex::new(book)))
            })
            .await
    }

    /// Commit the owner snapshot before publishing it. The blocking writer
    /// retains the lock even if a caller disconnects while awaiting the save.
    async fn update<T: Send + 'static>(
        &self,
        update: impl FnOnce(&mut Book) -> Result<T, WireError> + Send + 'static,
    ) -> Result<T, WireError> {
        let mut state = Arc::clone(self.book().await?).lock_owned().await;
        let path = self.path.clone();
        let changes = self.changes.clone();
        tokio::task::spawn_blocking(move || {
            let mut proposed = state.clone();
            let result = update(&mut proposed)?;
            let saved = records(&proposed);
            if saved != records(&state) {
                save(&path, &saved)?;
            }
            *state = proposed;
            drop(state);
            changes.send_replace(());
            Ok(result)
        })
        .await
        .map_err(|_task| persistence_error())?
    }

    pub(crate) async fn start(
        &self,
        session: SessionId,
        url: &ForgeUrl,
    ) -> Result<WatchStarted, WireError> {
        let (root, target) = self.authorized_target(session, url).await?;
        let existing = self
            .book()
            .await?
            .lock()
            .await
            .iter()
            .find(|(_, entry)| entry.matches(session, root, &target))
            .map(|(&id, entry)| (id, entry.watch.binding()));
        let previous = existing.map(|(id, _)| id);
        let snapshot = self
            .snapshot(&target, existing.and_then(|(_, binding)| binding))
            .await;
        // The provider read may have outlived a workspace/origin change.
        if self.authorized_target(session, url).await? != (root, target.clone()) {
            return Err(WireError::new(
                ErrorCode::Conflict,
                "the chat's checkout changed during the read",
            ));
        }
        let snapshot = match snapshot {
            Ok(snapshot) => snapshot,
            Err(error) => {
                if let Some(id) = previous
                    && let Some(status) = self.last_status(id, session, root, &target).await?
                {
                    return Ok(status);
                }
                return Err(lifetime::provider_error(&error));
            }
        };
        let id = ChangeWatchId::random();
        let answer = status_of(&target, &snapshot, false);
        let Some(watch) = ChangeWatch::start(id, &snapshot, Utc::now()) else {
            if answer.stale
                && let Some(id) = previous
                && let Some(previous) = self.last_status(id, session, root, &target).await?
            {
                return Ok(previous);
            }
            return Ok(answer);
        };
        self.register(
            id,
            previous,
            Entry {
                session,
                root,
                watch,
                stale: false,
                latest: answer,
                admission: Arc::new(Mutex::new(())),
            },
        )
        .await
    }

    async fn register(
        &self,
        id: ChangeWatchId,
        previous: Option<ChangeWatchId>,
        mut entry: Entry,
    ) -> Result<WatchStarted, WireError> {
        let sessions = Arc::clone(&self.sessions);
        self.update(move |book| {
            if sessions
                .live(entry.session)
                .is_none_or(|handle| handle.info().marks.archived_at.is_some())
            {
                return Err(WireError::new(
                    ErrorCode::NotFound,
                    "the calling chat is no longer active",
                ));
            }
            let current = book.iter().find(|(_, current)| {
                current.matches(entry.session, entry.root, entry.watch.target())
            });
            if previous.is_some() && current.map(|(&id, _)| id) != previous {
                // A Stop for this generation may have committed while we
                // rechecked it. Only a new request can create a new watch.
                return Ok(entry.latest);
            }
            entry.latest.subscribed = true;
            if let Some((_, current)) = current {
                if current.watch.binding() != entry.watch.binding() {
                    return Err(WireError::new(
                        ErrorCode::Conflict,
                        "the change request changed during registration",
                    ));
                }
                return Ok(entry.latest);
            }
            if book.len() >= MAX_WATCHES
                || book
                    .values()
                    .filter(|owner| owner.session == entry.session)
                    .count()
                    >= MAX_PER_CHAT
            {
                return Err(WireError::new(
                    ErrorCode::Unavailable,
                    "the change-request monitor limit is reached",
                ));
            }
            let answer = entry.latest.clone();
            let _replaced = book.insert(id, entry);
            Ok(answer)
        })
        .await
    }

    async fn last_status(
        &self,
        id: ChangeWatchId,
        session: SessionId,
        root: WorkspaceRoot,
        target: &WatchTarget,
    ) -> Result<Option<WatchStarted>, WireError> {
        let mut book = self.book().await?.lock().await;
        Ok(book
            .get_mut(&id)
            .filter(|entry| entry.matches(session, root, target))
            .map(|entry| {
                if !entry.stale {
                    self.changes.send_replace(());
                    entry.stale = true;
                }
                WatchStarted {
                    stale: true,
                    ..entry.latest.clone()
                }
            }))
    }

    pub(crate) async fn list(&self, session: SessionId) -> Result<BackgroundWork, WireError> {
        let book = self.book().await?.lock().await;
        let mut monitors: Vec<_> = book
            .values()
            .filter(|entry| entry.session == session)
            .filter_map(|entry| {
                let monitor = entry.watch.monitor()?;
                Some(BackgroundMonitor {
                    watch: monitor.generation,
                    url: monitor.url.clone(),
                    started_at: monitor.started_at,
                    stale: entry.stale,
                })
            })
            .collect();
        monitors.sort_by_key(|monitor| (monitor.started_at, monitor.watch));
        Ok(BackgroundWork { monitors })
    }

    pub(crate) fn changes(&self) -> watch::Receiver<()> {
        self.changes.subscribe()
    }

    pub(crate) async fn stop_exact(
        &self,
        session: SessionId,
        id: ChangeWatchId,
    ) -> Result<WatchStopped, WireError> {
        let Some(admission) = self.admission(session, id).await? else {
            return Ok(WatchStopped { removed: false });
        };
        let _admission = admission.lock().await;
        self.update(move |book| {
            let removed = book.get(&id).is_some_and(|entry| entry.session == session)
                && book.remove(&id).is_some();
            Ok(WatchStopped { removed })
        })
        .await
    }

    pub(crate) async fn stop_url(
        &self,
        session: SessionId,
        url: ForgeUrl,
    ) -> Result<WatchStopped, WireError> {
        let ids = self
            .owned_ids(session, |entry| {
                let target = entry.watch.target();
                WatchTarget::resolve(target.repo(), &url)
                    .as_ref()
                    .map(WatchTarget::url)
                    == Some(target.url())
            })
            .await?;
        let mut removed = false;
        for id in ids {
            removed |= self.stop_exact(session, id).await?.removed;
        }
        Ok(WatchStopped { removed })
    }

    pub(crate) async fn forget_session(&self, session: SessionId) -> Result<(), WireError> {
        for id in self.owned_ids(session, |_| true).await? {
            let _removed = self.stop_exact(session, id).await?;
        }
        Ok(())
    }

    async fn owned_ids(
        &self,
        session: SessionId,
        wanted: impl Fn(&Entry) -> bool,
    ) -> Result<Vec<ChangeWatchId>, WireError> {
        let book = self.book().await?.lock().await;
        Ok(book
            .iter()
            .filter(|(_, entry)| entry.session == session && wanted(entry))
            .map(|(&id, _)| id)
            .collect())
    }

    async fn admission(
        &self,
        session: SessionId,
        id: ChangeWatchId,
    ) -> Result<Option<Arc<Mutex<()>>>, WireError> {
        let book = self.book().await?.lock().await;
        Ok(book
            .get(&id)
            .filter(|entry| entry.session == session)
            .map(|entry| Arc::clone(&entry.admission)))
    }
}

fn records(book: &Book) -> Vec<Saved> {
    book.iter()
        .filter_map(|(&id, entry)| {
            Some(Saved {
                id,
                session: entry.session,
                root: entry.root,
                checkpoint: entry.watch.checkpoint()?,
                latest: entry.latest.clone(),
            })
        })
        .collect()
}

fn load(path: &Path) -> Result<Book, WireError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() && metadata.len() <= MAX_FILE => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Book::new()),
        Ok(_) | Err(_) => return Err(persistence_error()),
    }
    let file = fs::File::open(path).map_err(|_io| persistence_error())?;
    let mut bytes = Vec::new();
    let _read = file
        .take(MAX_FILE.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|_io| persistence_error())?;
    let saved: Vec<Saved> = serde_json::from_slice(&bytes).map_err(|_json| persistence_error())?;
    if saved.len() > MAX_WATCHES || u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_FILE {
        return Err(persistence_error());
    }
    saved
        .into_iter()
        .map(|saved| {
            let watch =
                ChangeWatch::restore(saved.id, saved.checkpoint).ok_or_else(persistence_error)?;
            if watch.target().url() != &saved.latest.url {
                return Err(persistence_error());
            }
            Ok((
                saved.id,
                Entry {
                    session: saved.session,
                    root: saved.root,
                    watch,
                    stale: true,
                    latest: saved.latest,
                    admission: Arc::new(Mutex::new(())),
                },
            ))
        })
        .collect()
}

fn status_of(target: &WatchTarget, snapshot: &WatchSnapshot, subscribed: bool) -> WatchStarted {
    WatchStarted {
        url: target.url().clone(),
        pull: snapshot.pull().summary.clone(),
        checks: snapshot.pull().checks.clone(),
        subscribed,
        stale: !snapshot.is_complete(),
    }
}

fn save(path: &Path, saved: &[Saved]) -> Result<(), WireError> {
    let bytes = serde_json::to_vec(saved).map_err(|_json| persistence_error())?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_FILE {
        return Err(persistence_error());
    }
    vessel_fleet::write_private(path, &bytes).map_err(|_io| persistence_error())
}

fn persistence_error() -> WireError {
    WireError::new(
        ErrorCode::Unavailable,
        "the change-request watches could not be saved or read",
    )
}

fn unsupported() -> WireError {
    WireError::new(
        ErrorCode::Unsupported,
        "this checkout has no supported change-request provider",
    )
}
