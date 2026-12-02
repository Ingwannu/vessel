//! Keep one device-local writer across scope remounts. The watch channel
//! coalesces navigation during a disk write and normal quit flushes its tail.

use std::sync::{Arc, Mutex};

use gpui::{App, Global};
use tokio::{runtime::Handle, sync::watch};
use vessel_app_link::paseo::projects::{
    HostId,
    tabs_store::{HostTabs, WorkspaceBookmarks, WorkspaceFile, WorkspaceFileError},
};

struct Commit {
    revision: u64,
    data: WorkspaceBookmarks,
}

struct Disk {
    file: WorkspaceFile,
    persisted: Mutex<u64>,
}

impl Disk {
    fn write(&self, commit: &Commit) -> Result<(), WorkspaceFileError> {
        let mut persisted = self.persisted.lock().map_err(|_poisoned| {
            WorkspaceFileError::Io(std::io::Error::other("workspace writer stopped"))
        })?;
        if *persisted < commit.revision {
            self.file.save(&commit.data)?;
            *persisted = commit.revision;
        }
        Ok(())
    }
}

struct Persistence {
    current: Arc<Commit>,
    disk: Option<Arc<Disk>>,
    queue: Option<watch::Sender<Arc<Commit>>>,
}

impl Global for Persistence {}

pub(in crate::paseo) fn install_workspace_persistence(runtime: &Handle, cx: &mut App) {
    if cx.try_global::<Persistence>().is_some() {
        return;
    }
    let (data, disk) =
        match WorkspaceFile::locate().and_then(|file| file.load().map(|data| (file, data))) {
            Ok((file, data)) => (
                data,
                Some(Arc::new(Disk {
                    file,
                    persisted: Mutex::new(0),
                })),
            ),
            Err(error) => {
                tracing::warn!(%error, "Workspace tab persistence disabled for this launch");
                (WorkspaceBookmarks::default(), None)
            }
        };
    let current = Arc::new(Commit { revision: 0, data });
    let queue = disk
        .as_ref()
        .map(|disk| start(runtime, Arc::clone(disk), Arc::clone(&current)));
    cx.set_global(Persistence {
        current,
        disk,
        queue,
    });
}

fn start(runtime: &Handle, disk: Arc<Disk>, initial: Arc<Commit>) -> watch::Sender<Arc<Commit>> {
    let (send, mut recv) = watch::channel(initial);
    let _writer = runtime.spawn(async move {
        while recv.changed().await.is_ok() {
            let current = Arc::clone(&recv.borrow_and_update());
            let disk = Arc::clone(&disk);
            let result = tokio::task::spawn_blocking(move || disk.write(&current)).await;
            if !matches!(result, Ok(Ok(()))) {
                tracing::warn!("Workspace tabs could not be saved");
            }
        }
    });
    send
}

pub(super) fn host(id: &HostId, cx: &App) -> HostTabs {
    cx.try_global::<Persistence>()
        .map_or_else(HostTabs::default, |store| store.current.data.host(id))
}

pub(super) fn remember(id: &HostId, tabs: &HostTabs, cx: &mut App) {
    let Some(store) = cx.try_global::<Persistence>() else {
        return;
    };
    if store.current.data.host(id) == *tabs {
        return;
    }
    let mut data = store.current.data.clone();
    data.remember(id.clone(), tabs.clone());
    let current = Arc::new(Commit {
        revision: store.current.revision.saturating_add(1),
        data,
    });
    let disk = store.disk.clone();
    let queue = store.queue.clone();
    if let Some(queue) = &queue {
        let _previous = queue.send_replace(Arc::clone(&current));
    }
    cx.set_global(Persistence {
        current,
        disk,
        queue,
    });
}

pub(in crate::paseo) fn flush_workspace_persistence(cx: &App) {
    let Some(store) = cx.try_global::<Persistence>() else {
        return;
    };
    if let Some(disk) = &store.disk
        && let Err(error) = disk.write(&store.current)
    {
        tracing::warn!(%error, "Workspace tabs could not be saved on quit");
    }
}
