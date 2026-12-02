//! A file of a root kept on this computer (Paseo's Explorer "Download",
//! ADR 0105): fetched page by page with `file.read_bytes` through the
//! client's one checked loop, into a file beside the chosen one that
//! takes the chosen name only when it is the whole version.
//!
//! [Decision Log]
//! - Purpose: a copy of a project file on this computer, as Paseo's
//!   desktop download keeps one where the person says.
//! - Constraint: the node gives a file of at most 64 MiB in pages of at
//!   most 256 KiB, each bound to the first page's version (ADR 0083); the
//!   client's `fetch_workspace_file` checks each page and leaves the
//!   whole-file check and the keeping to the sink.
//! - Alternatives: hold the file in memory and write it at the end (up to
//!   64 MiB per download); write straight to the chosen path (a failed or
//!   changed transfer would leave a broken file where the person expects
//!   theirs).
//! - Choice: a sink that writes a hidden partial file in the chosen
//!   folder, hashing as it writes; at the end it is renamed over the chosen
//!   path only if its SHA-256 is the version's. Anything else removes it.
//!   Each admitted page goes through the same client loop. One latest-value
//!   notice reports bytes the partial file has accepted without blocking I/O.
//! - Cost: the folder needs room for the partial file beside an old one it
//!   replaces; a rename over an existing file replaces it (the save dialog
//!   asked). The hash runs once more over bytes the node already hashed.

use std::ffi::{OsStr, OsString};
use std::fs::{File, OpenOptions};
use std::io::{self, Write as _};
use std::path::PathBuf;

use sha2::{Digest as _, Sha256};
use tokio::sync::watch;
use vessel_app_view::{
    connection::ConnectionContext,
    workspace::{file_panels::DownloadFailure, problem::Problem},
};
use vessel_client::{
    CallError, ChunkSink, FetchError, WorkspaceFileCallError, WorkspaceFileFetchError,
    WorkspaceFilePageError, fetch_workspace_file_with,
};
use vessel_proto::workspace::ContentHash;
use vessel_proto::workspace::panel_files::{FileBytePage, FileRevision, FileSize, ReadFileBytes};

use super::calls::file_problem;
use super::{Download, DownloadStatus};
use crate::{DeliveryGuard, State, connections::SelectedConnection};

/// Partial names tried before a download gives up (another download of
/// the same name may hold one).
const PARTIAL_NAMES: u32 = 16;

impl State {
    pub(crate) fn download_workspace_file(&self, download: Download) {
        let Ok(selected) = self.selected_connection(download.scope.connection()) else {
            download.refuse(Problem::Gone(String::new()));
            return;
        };
        drop(tokio::spawn(async move {
            let result = fetch(&selected, &download).await;
            download.finish(result);
        }));
    }
}

async fn read(
    selected: &SelectedConnection,
    updates: &watch::Sender<DownloadStatus>,
    request: ReadFileBytes,
) -> Result<FileBytePage, WorkspaceFileCallError> {
    tokio::select! {
        biased;
        () = updates.closed() => Err(CallError::Disconnected.into()),
        page = selected.read_workspace_byte_page(request) => page,
    }
}

async fn fetch(selected: &SelectedConnection, download: &Download) -> Result<(), DownloadFailure> {
    let to = download.to.clone();
    let progress = Progress {
        source: download.scope.connection().clone(),
        guard: selected.delivery_guard(),
        updates: download.updates.clone(),
    };
    fetch_workspace_file_with(
        download.scope.root(),
        download.path.clone(),
        |request| read(selected, &download.updates, request),
        move |revision| {
            progress.check()?;
            Output::create(to, revision, Some(progress))
        },
    )
    .await
    .map(drop)
    .map_err(|error| failure(&error))
}

struct Progress {
    source: ConnectionContext,
    guard: DeliveryGuard,
    updates: watch::Sender<DownloadStatus>,
}

impl Progress {
    fn check(&self) -> io::Result<()> {
        if self.updates.is_closed() || self.guard.validate(&self.source).is_err() {
            return Err(io::Error::new(
                io::ErrorKind::NotConnected,
                "download source was closed",
            ));
        }
        Ok(())
    }
}

/// A fetch's error as a download's failure.
pub(super) fn failure(error: &WorkspaceFileFetchError) -> DownloadFailure {
    match error {
        WorkspaceFileFetchError::Read(error)
        | WorkspaceFileFetchError::Transfer(FetchError::Read(WorkspaceFilePageError::Call(
            error,
        ))) => DownloadFailure::Call(file_problem(error)),
        WorkspaceFileFetchError::Transfer(FetchError::Sink(error))
            if error.kind() == io::ErrorKind::InvalidData =>
        {
            DownloadFailure::Inconsistent
        }
        WorkspaceFileFetchError::Page(_)
        | WorkspaceFileFetchError::Hash(_)
        | WorkspaceFileFetchError::Transfer(
            FetchError::Read(WorkspaceFilePageError::Page(_)) | FetchError::Oversized(_),
        ) => DownloadFailure::Inconsistent,
        WorkspaceFileFetchError::Sink(error)
        | WorkspaceFileFetchError::Transfer(FetchError::Sink(error))
            if error.kind() == io::ErrorKind::NotConnected =>
        {
            DownloadFailure::Call(Problem::Gone(String::new()))
        }
        WorkspaceFileFetchError::Sink(error)
        | WorkspaceFileFetchError::Transfer(FetchError::Sink(error)) => {
            DownloadFailure::Local(error.to_string())
        }
        WorkspaceFileFetchError::Transfer(FetchError::Task(error)) => {
            DownloadFailure::Local(error.to_string())
        }
    }
}

/// A partial file, removed unless it was kept.
struct Partial {
    path: PathBuf,
    kept: bool,
}

impl Drop for Partial {
    fn drop(&mut self) {
        if !self.kept {
            // Nothing to tell anyone: a partial that cannot be removed is
            // a hidden file the person may delete; the download's own
            // error is what is reported.
            let _removed = std::fs::remove_file(&self.path);
        }
    }
}

/// Where the pages go: the partial file, hashed as it is written.
struct Output {
    file: File,
    hasher: Sha256,
    expected: ContentHash,
    to: PathBuf,
    partial: Partial,
    progress: Option<Progress>,
    written: FileSize,
    total: FileSize,
}

impl Output {
    /// A new partial file beside `to` (never an existing file), for the
    /// version `revision`.
    fn create(
        to: PathBuf,
        revision: &FileRevision,
        progress: Option<Progress>,
    ) -> io::Result<Self> {
        let (Some(folder), Some(name)) = (to.parent(), to.file_name()) else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "a download needs a file name in a folder",
            ));
        };
        let mut attempt = 0_u32;
        loop {
            let path = folder.join(partial_name(name, attempt));
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(file) => {
                    return Ok(Self {
                        file,
                        hasher: Sha256::new(),
                        expected: revision.hash.clone(),
                        to,
                        partial: Partial { path, kept: false },
                        progress,
                        written: FileSize(0),
                        total: revision.size,
                    });
                }
                Err(error)
                    if error.kind() == io::ErrorKind::AlreadyExists && attempt < PARTIAL_NAMES =>
                {
                    attempt = attempt.saturating_add(1);
                }
                Err(error) => return Err(error),
            }
        }
    }
}

/// `.name.N.download`: hidden, beside the chosen name.
fn partial_name(name: &OsStr, attempt: u32) -> OsString {
    let mut partial = OsString::from(".");
    partial.push(name);
    partial.push(format!(".{attempt}.download"));
    partial
}

impl ChunkSink for Output {
    fn write(&mut self, data: &[u8]) -> io::Result<()> {
        if let Some(progress) = &self.progress {
            progress.check()?;
        }
        self.file.write_all(data)?;
        self.hasher.update(data);
        if let Some(progress) = &self.progress {
            progress.check()?;
            let written = u64::try_from(data.len())
                .ok()
                .and_then(|bytes| self.written.0.checked_add(bytes))
                .ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidData, "download size overflow")
                })?;
            self.written = FileSize(written);
            let _closed = progress.updates.send(DownloadStatus::Transferring {
                written: self.written,
                total: self.total,
            });
        }
        Ok(())
    }

    fn finish(self) -> io::Result<()> {
        let Self {
            mut file,
            hasher,
            expected,
            to,
            mut partial,
            progress,
            ..
        } = self;
        file.flush()?;
        file.sync_all()?;
        // Closed before the rename: Windows does not rename an open file.
        drop(file);
        if ContentHash::from_sha256(hasher.finalize().into()) != expected {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "the bytes downloaded are not the file's version",
            ));
        }
        // A sink runs off the async worker. Check ownership again after
        // flushing and hashing, at the last boundary before publication.
        if let Some(progress) = progress {
            progress.check()?;
        }
        std::fs::rename(&partial.path, &to)?;
        partial.kept = true;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Command, Link,
        testing::{self, Scenario},
    };
    use vessel_app_view::{machine_book::Name, workspace::file_scope::FileScope};
    use vessel_proto::{
        Call, Outcome, ProjectId, Reply,
        workspace::{
            RelPath, WorkspaceRoot,
            panel_files::{FileBytes, FileOffset},
        },
    };

    fn revision(bytes: &[u8]) -> FileRevision {
        FileRevision {
            size: FileSize(u64::try_from(bytes.len()).unwrap()),
            hash: ContentHash::from_sha256(Sha256::digest(bytes).into()),
        }
    }

    /// A folder of the test's own under the system's temporary folder,
    /// removed when dropped.
    struct Folder(PathBuf);

    impl Folder {
        fn new(test: &str) -> Self {
            let path = std::env::temp_dir().join(format!(
                "vessel-link-download-{}-{test}",
                ProjectId::random()
            ));
            std::fs::create_dir(&path).unwrap();
            Self(path)
        }

        fn path(&self) -> &std::path::Path {
            &self.0
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _removed = std::fs::remove_dir_all(&self.0);
        }
    }

    fn partials(folder: &std::path::Path) -> Vec<OsString> {
        std::fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .filter(|name| name.to_string_lossy().ends_with(".download"))
            .collect()
    }

    #[test]
    fn the_whole_version_takes_the_chosen_name_over_an_old_file() {
        let folder = Folder::new("whole");
        let to = folder.path().join("notes.txt");
        std::fs::write(&to, b"old").unwrap();
        let mut output = Output::create(to.clone(), &revision(b"hello\n"), None).unwrap();
        output.write(b"hel").unwrap();
        output.write(b"lo\n").unwrap();
        output.finish().unwrap();
        assert_eq!(std::fs::read(&to).unwrap(), b"hello\n");
        assert!(partials(folder.path()).is_empty());
    }

    #[test]
    fn other_bytes_or_an_unfinished_download_leave_nothing() {
        let folder = Folder::new("other");
        let to = folder.path().join("notes.txt");
        let mut output = Output::create(to.clone(), &revision(b"hello\n"), None).unwrap();
        output.write(b"HELLO\n").unwrap();
        let error = output.finish().unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert!(!to.exists());
        let mut dropped = Output::create(to.clone(), &revision(b"hello\n"), None).unwrap();
        dropped.write(b"he").unwrap();
        drop(dropped);
        assert!(!to.exists());
        assert!(partials(folder.path()).is_empty());
    }

    #[test]
    fn a_partial_name_in_use_takes_the_next() {
        let folder = Folder::new("next");
        let to = folder.path().join("notes.txt");
        let first = Output::create(to.clone(), &revision(b"a"), None).unwrap();
        let second = Output::create(to, &revision(b"a"), None).unwrap();
        assert_ne!(first.partial.path, second.partial.path);
        assert_eq!(partials(folder.path()).len(), 2);
    }

    #[test]
    fn a_sink_hash_refusal_is_an_inconsistent_download() {
        let refused = WorkspaceFileFetchError::Transfer(FetchError::Sink(io::Error::new(
            io::ErrorKind::InvalidData,
            "the bytes downloaded are not the file's version",
        )));
        assert_eq!(failure(&refused), DownloadFailure::Inconsistent);
        let full = WorkspaceFileFetchError::Transfer(FetchError::Sink(io::Error::new(
            io::ErrorKind::StorageFull,
            "no space",
        )));
        assert!(matches!(failure(&full), DownloadFailure::Local(_)));
    }

    fn page(
        revision: FileRevision,
        offset: FileOffset,
        bytes: &'static [u8],
        next: Option<FileOffset>,
    ) -> Outcome {
        Outcome::Ok(Reply::ReadFileBytes(FileBytePage {
            revision,
            offset,
            bytes: FileBytes::new(bytes.into()).unwrap(),
            next,
        }))
    }

    fn finish(updates: &mut watch::Receiver<DownloadStatus>) -> DownloadStatus {
        // Only the status wait needs a timer. The scenario owns the transport runtime.
        tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap()
            .block_on(async {
                let settled = testing::phase(
                    "download result",
                    updates.wait_for(|status| matches!(status, DownloadStatus::Finished(_))),
                )
                .await
                .unwrap();
                settled.clone()
            })
    }

    fn first_page(
        link: &Link,
        scene: &mut Scenario,
        to: &std::path::Path,
    ) -> watch::Receiver<DownloadStatus> {
        let root = WorkspaceRoot::Project {
            project: ProjectId::random(),
        };
        let path: RelPath = "source.bin".parse().unwrap();
        let revision = revision(b"hello");
        let (download, updates) = Download::new(
            FileScope::new(scene.context(), root),
            path.clone(),
            to.to_path_buf(),
        );
        assert_eq!(*updates.borrow(), DownloadStatus::Starting);
        link.submit(Command::Download(download)).unwrap();
        assert!(
            matches!(scene.request(link).unwrap(), Call::ReadFileBytes(ask)
            if ask.root == root && ask.path == path && ask.offset == FileOffset::ZERO && ask.expected.is_none())
        );
        let next = FileOffset::try_from(2).unwrap();
        scene
            .reply(
                link,
                page(revision.clone(), FileOffset::ZERO, b"he", Some(next)),
            )
            .unwrap();
        // The continuation is requested only after the first blocking write.
        assert!(
            matches!(scene.request(link).unwrap(), Call::ReadFileBytes(ask)
            if ask.root == root && ask.path == path && ask.offset == next && ask.expected == Some(revision))
        );
        assert_eq!(
            *updates.borrow(),
            DownloadStatus::Transferring {
                written: FileSize(2),
                total: FileSize(5)
            }
        );
        updates
    }

    #[test]
    fn workspace_download_progress_counts_staged_bytes_and_finishes_after_publication() {
        let folder = Folder::new("paged-progress");
        let to = folder.path().join("copy.bin");
        std::fs::write(&to, b"existing").unwrap();
        let (link, mut scene) = Scenario::start(&Name::parse("fixture").unwrap()).unwrap();
        let mut updates = first_page(&link, &mut scene, &to);
        assert_eq!(std::fs::read(&to).unwrap(), b"existing");
        let in_progress = partials(folder.path());
        assert_eq!(in_progress.len(), 1);
        assert_eq!(
            std::fs::read(folder.path().join(in_progress.first().unwrap())).unwrap(),
            b"he"
        );
        scene
            .reply(
                &link,
                page(
                    revision(b"hello"),
                    FileOffset::try_from(2).unwrap(),
                    b"llo",
                    None,
                ),
            )
            .unwrap();
        assert_eq!(finish(&mut updates), DownloadStatus::Finished(Ok(())));
        assert_eq!(std::fs::read(&to).unwrap(), b"hello");
        assert!(partials(folder.path()).is_empty());
        scene.close(&link).unwrap();
    }

    #[test]
    fn workspace_download_progress_retires_without_publishing_or_readmitting_a_source() {
        let folder = Folder::new("paged-retired");
        let to = folder.path().join("copy.bin");
        std::fs::write(&to, b"existing").unwrap();
        let (link, mut scene) = Scenario::start(&Name::parse("fixture").unwrap()).unwrap();
        let original = scene.context();
        let mut updates = first_page(&link, &mut scene, &to);
        scene.retire(&link).unwrap();
        assert!(matches!(
            finish(&mut updates),
            DownloadStatus::Finished(Err(DownloadFailure::Call(Problem::Gone(_))))
        ));
        assert_eq!(std::fs::read(&to).unwrap(), b"existing");
        assert!(partials(folder.path()).is_empty());
        assert_eq!(
            scene
                .transcript(&link)
                .unwrap()
                .iter()
                .filter(|call| matches!(call, Call::ReadFileBytes(_)))
                .count(),
            2
        );

        let replacement = scene
            .reconnect(&link, testing::Reconnect::DifferentNode)
            .unwrap();
        assert_eq!(replacement.machine(), original.machine());
        assert_ne!(replacement.node(), original.node());
        let root = WorkspaceRoot::Project {
            project: ProjectId::random(),
        };
        let already_retired = folder.path().join("stale.bin");
        let (request, mut updates) = Download::new(
            FileScope::new(original, root),
            "source.bin".parse().unwrap(),
            already_retired.clone(),
        );
        link.submit(Command::Download(request)).unwrap();
        assert!(matches!(
            finish(&mut updates),
            DownloadStatus::Finished(Err(DownloadFailure::Call(Problem::Gone(_))))
        ));
        assert!(!already_retired.exists());
        assert!(
            scene
                .transcript(&link)
                .unwrap()
                .iter()
                .all(|call| !matches!(call, Call::ReadFileBytes(_)))
        );
        scene.close(&link).unwrap();
    }
}
