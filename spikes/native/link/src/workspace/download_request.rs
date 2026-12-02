//! Each download owns one bounded stream back to its original caller.

use std::path::PathBuf;

use tokio::sync::watch;
use vessel_app_view::workspace::{
    file_panels::DownloadFailure, file_scope::FileScope, problem::Problem,
};
use vessel_proto::workspace::{RelPath, panel_files::FileSize};

/// A snapshot of the local transfer. Progress counts complete writes to
/// the temporary file. Only Finished can confirm the destination exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DownloadStatus {
    /// Waiting for the first validated page. The size is unknown.
    Starting,
    /// Bytes successfully written against the validated source's size.
    Transferring {
        /// Bytes written to the partial output.
        written: FileSize,
        /// Expected bytes from the original revision.
        total: FileSize,
    },
    /// The atomic destination was published or the transfer failed.
    Finished(Result<(), DownloadFailure>),
}

/// Keep a file from an exact selected connection and workspace root.
#[derive(Debug)]
pub struct Download {
    pub(super) scope: FileScope,
    pub(super) path: RelPath,
    pub(super) to: PathBuf,
    pub(super) updates: watch::Sender<DownloadStatus>,
}

impl Download {
    /// Pair the request with a latest-value channel. A stalled UI does
    /// not queue one notification for each page or delay the transfer.
    #[must_use]
    pub fn new(
        scope: FileScope,
        path: RelPath,
        to: PathBuf,
    ) -> (Self, watch::Receiver<DownloadStatus>) {
        let (updates, receiver) = watch::channel(DownloadStatus::Starting);
        (
            Self {
                scope,
                path,
                to,
                updates,
            },
            receiver,
        )
    }

    /// Settle the original request if dispatch was refused.
    pub fn refuse(self, problem: Problem) {
        self.finish(Err(DownloadFailure::Call(problem)));
    }

    pub(super) fn finish(self, result: Result<(), DownloadFailure>) {
        let _closed = self.updates.send(DownloadStatus::Finished(result));
    }
}
