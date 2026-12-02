//! Finite single-file observation watches a parent directory, so atomic
//! replacements remain visible without a recursive repository watch.
//! The request owns and drops its watcher on every completion path.

use std::path::{Path, PathBuf};
use std::time::Duration;

use notify::{RecursiveMode, Watcher as _};
use tokio::sync::watch;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;
use vessel_proto::workspace::{RelPath, panel_files::ObservedFile};

use super::{FileError, binary::observed, blocking};
use crate::paths::Root;

/// No OS watch outlives this request's finite heartbeat interval.
pub const OBSERVE_HEARTBEAT: Duration = Duration::from_secs(30);
const FALLBACK_POLL: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Copy)]
enum Signal {
    Quiet,
    Dirty,
    Failed,
}

struct Observation {
    watcher: notify::RecommendedWatcher,
    changed: watch::Receiver<Signal>,
}

impl Observation {
    async fn start(root: &Root, path: &RelPath) -> Result<Option<Self>, FileError> {
        let (root, path) = (root.clone(), path.clone());
        blocking(move || {
            let mut targets = vec![path.under(root.path())];
            let actual = match root.existing(&path) {
                Ok(actual) => Some(actual),
                Err(crate::paths::PathError::NotFound(_)) => None,
                Err(error) => return Err(error.into()),
            };
            match root.entry(&path) {
                Ok(entry) => targets.push(entry.path),
                Err(crate::paths::PathError::NotFound(_)) => {}
                Err(error) => return Err(error.into()),
            }
            let mut parent = path.parent().ok_or(crate::paths::PathError::Root)?;
            let directory = loop {
                match root.existing(&parent) {
                    Ok(directory) => break directory,
                    Err(crate::paths::PathError::NotFound(_)) => {
                        parent = parent.parent().ok_or(crate::paths::PathError::Root)?;
                    }
                    Err(error) => return Err(error.into()),
                }
            };
            let actual_parent = actual
                .as_ref()
                .and_then(|path| path.parent())
                .map(Path::to_path_buf);
            if let Some(actual) = actual {
                targets.push(actual);
            }
            match Self::watch(targets, &directory, actual_parent.as_deref()) {
                Ok(watcher) => Ok(Some(watcher)),
                Err(error) => {
                    tracing::debug!(%error, "file watcher unavailable; polling instead");
                    Ok(None)
                }
            }
        })
        .await
    }

    fn watch(
        targets: Vec<PathBuf>,
        directory: &Path,
        actual_parent: Option<&Path>,
    ) -> Result<Self, notify::Error> {
        let (sender, changed) = watch::channel(Signal::Quiet);
        let mut watcher =
            notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
                let signal = match event {
                    Ok(event)
                        if !event.kind.is_access()
                            && targets.iter().any(|target| relevant(&event.paths, target)) =>
                    {
                        Signal::Dirty
                    }
                    Ok(_) => return,
                    Err(error) => {
                        tracing::debug!(%error, "file watcher stopped; polling instead");
                        Signal::Failed
                    }
                };
                let _sent = sender.send_if_modified(|current| {
                    // Keep the failure until the request switches to polling.
                    if matches!(current, Signal::Failed) {
                        return false;
                    }
                    *current = signal;
                    true
                });
            })?;
        if let Some(parent) = actual_parent.filter(|parent| *parent != directory) {
            watcher.watch(parent, RecursiveMode::NonRecursive)?;
        }
        watcher.watch(directory, RecursiveMode::NonRecursive)?;
        Ok(Self { watcher, changed })
    }

    /// Wake to re-read, or report that the backend failed while waiting.
    async fn wait(&mut self, deadline: Instant) -> bool {
        if tokio::time::timeout_at(deadline, self.changed.changed())
            .await
            .is_ok_and(|result| result.is_err())
        {
            return false;
        }
        !matches!(*self.changed.borrow_and_update(), Signal::Failed)
    }

    async fn close(self) -> Result<(), FileError> {
        // Platform watcher destructors can wait for their worker thread.
        tokio::task::spawn_blocking(move || drop(self.watcher))
            .await
            .map_err(|_invalid| FileError::Task)
    }
}

fn relevant(paths: &[PathBuf], target: &Path) -> bool {
    paths.is_empty() || paths.iter().any(|path| target.starts_with(path))
}

fn heartbeat_deadline() -> Instant {
    let now = Instant::now();
    now.checked_add(OBSERVE_HEARTBEAT).unwrap_or(now)
}

/// Snapshot a file, or wait finitely for a filesystem invalidation.
///
/// # Errors
/// Scope and disk refusals remain errors, including during watcher fallback.
pub async fn observe(
    root: &Root,
    path: &RelPath,
    after: Option<&ObservedFile>,
    cancel: &CancellationToken,
) -> Result<ObservedFile, FileError> {
    if cancel.is_cancelled() {
        return Err(FileError::Task);
    }
    let Some(after) = after else {
        return observed(root, path).await;
    };
    let deadline = heartbeat_deadline();
    if let Some(mut watcher) = Observation::start(root, path).await? {
        let current = observed(root, path).await;
        let should_wait = current.as_ref().is_ok_and(|current| current == after);
        let wake = if should_wait {
            cancel.run_until_cancelled(watcher.wait(deadline)).await
        } else {
            Some(true)
        };
        watcher.close().await?;
        match wake {
            None => return Err(FileError::Task),
            Some(true) if !should_wait => return current,
            Some(true) => return observed(root, path).await,
            Some(false) => {}
        }
    }
    poll(root, path, after, deadline, cancel).await
}

async fn poll(
    root: &Root,
    path: &RelPath,
    after: &ObservedFile,
    deadline: Instant,
    cancel: &CancellationToken,
) -> Result<ObservedFile, FileError> {
    while !cancel.is_cancelled() {
        let current = observed(root, path).await?;
        let now = Instant::now();
        if &current != after || now >= deadline {
            return Ok(current);
        }
        let next = now
            .checked_add(FALLBACK_POLL)
            .unwrap_or(deadline)
            .min(deadline);
        let _wake = cancel
            .run_until_cancelled(tokio::time::sleep_until(next))
            .await;
    }
    Err(FileError::Task)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn parent_watch_survives_atomic_replace_and_deletion_without_sleep() {
        let temp = tempfile::tempdir().unwrap();
        let root = Root::open(temp.path()).unwrap();
        let path: RelPath = "file.rs".parse().unwrap();
        std::fs::write(temp.path().join("file.rs"), "before").unwrap();
        let before = observed(&root, &path).await.unwrap();
        let mut watching = Observation::start(&root, &path).await.unwrap().unwrap();
        std::fs::write(temp.path().join("replacement"), "after").unwrap();
        std::fs::rename(temp.path().join("replacement"), temp.path().join("file.rs")).unwrap();
        assert!(watching.wait(heartbeat_deadline()).await);
        assert_ne!(observed(&root, &path).await.unwrap(), before);
        std::fs::remove_file(temp.path().join("file.rs")).unwrap();
        assert!(watching.wait(heartbeat_deadline()).await);
        assert_eq!(observed(&root, &path).await.unwrap(), ObservedFile::Missing);
    }

    #[tokio::test(start_paused = true)]
    async fn watcher_fallback_finds_disk_changes_and_stops_on_cancellation() {
        let temp = tempfile::tempdir().unwrap();
        let root = Root::open(temp.path()).unwrap();
        let path = "file.rs".parse().unwrap();
        let file = root.path().join("file.rs");
        std::fs::write(&file, "before").unwrap();
        let before = observed(&root, &path).await.unwrap();
        let cancel = CancellationToken::new();
        let deadline = heartbeat_deadline();
        let mut answer = std::pin::pin!(poll(&root, &path, &before, deadline, &cancel));
        tokio::select! {
            _ = &mut answer => panic!("the same revision must keep waiting"),
            () = tokio::time::sleep(Duration::from_secs(1)) => {}
        }
        std::fs::write(&file, "after").unwrap();
        assert_ne!(answer.await.unwrap(), before);

        let latest = observed(&root, &path).await.unwrap();
        let mut answer = std::pin::pin!(poll(&root, &path, &latest, deadline, &cancel));
        tokio::select! {
            _ = &mut answer => panic!("the same revision must keep waiting"),
            () = tokio::time::sleep(Duration::from_secs(1)) => {}
        }
        cancel.cancel();
        assert!(matches!(answer.await, Err(FileError::Task)));
    }
}
