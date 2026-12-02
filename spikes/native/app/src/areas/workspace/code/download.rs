//! The Explorer's Download (Paseo's `fileActions.download`, ADR 0105): the
//! person chooses where the file goes, the link fetches it there, and a
//! toast says how it ended (Paseo's download toast).
//!
//! [Decision Log]
//! - Purpose: keep a copy of a project file on this computer.
//! - Constraint: the file is on the node's machine; this computer's folder
//!   is the person's to choose. Paseo's desktop hands the bytes to the
//!   browser's download, which asks where to save.
//! - Choice: the platform's save dialog, starting in the Downloads folder
//!   with the file's name; the link writes there only once the whole
//!   version arrived (`link::workspace::download`). A refusal, a changed
//!   file, a write that failed or a save dialog the platform could not show
//!   is one toast, as Paseo's.
//! - Cost: one latest-value snapshot follows the bytes written. A progress
//!   notice can be replaced by other notices without stealing their place.

use std::path::PathBuf;

use vessel_app_kit::ui::Context;
use vessel_app_link::{
    Command,
    workspace::{Download, DownloadStatus},
};
use vessel_app_view::toasts::ToastTone;
use vessel_app_view::workspace::{
    file_panels::DownloadFailure, file_scope::FileScope, problem::Problem,
};
use vessel_proto::workspace::RelPath;

use super::{
    CodePanel,
    shown_source::{RootReceipt, ShownChangesContext},
};
use crate::shell::Shell;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod changes_tests;

#[derive(Debug, Clone)]
pub(super) enum Source {
    Files {
        scope: FileScope,
        origin: RootReceipt,
    },
    Changes(ShownChangesContext),
}

impl Source {
    fn current(&self, shell: &Shell) -> bool {
        match self {
            Self::Files { origin, .. } => origin.current(),
            Self::Changes(shown) => shell.shown_changes_is_current(shown),
        }
    }
}

impl CodePanel {
    pub(super) fn download_source(&self) -> Option<Source> {
        let (_, root) = self.root()?;
        let origin = self
            .target
            .as_ref()?
            .receipt
            .as_ref()
            .filter(|receipt| receipt.current())?;
        Some(Source::Files {
            scope: FileScope::new(origin.context.clone(), *root),
            origin: origin.clone(),
        })
    }
}

impl Shell {
    /// Ask where `path` goes on this computer, then download it there.
    pub(super) fn choose_download(
        &mut self,
        path: RelPath,
        source: Option<Source>,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(source) = source.filter(|source| source.current(self)) else {
            self.download_picker_failed(DownloadFailure::Call(Problem::Gone(String::new())), cx);
            return;
        };
        let name = path.file_name().unwrap_or_default().to_owned();
        let chosen = cx.prompt_for_new_path(&start_folder(), Some(&name));
        cx.spawn(async move |this, cx| {
            let picked = chosen.await;
            let _gone = this.update(cx, |shell, cx| match picked {
                Ok(Ok(Some(to))) => {
                    shell.download_picked(source, path, to, cx);
                }
                // The platform could not show its save dialog (no desktop
                // portal): say so rather than nothing.
                Ok(Err(error)) => {
                    let failure = DownloadFailure::Local(error.to_string());
                    shell.download_picker_failed(failure, cx);
                }
                // The person closed the dialog, or the window went.
                Ok(Ok(None)) | Err(_) => {}
            });
        })
        .detach();
    }

    fn download_picked(
        &mut self,
        source: Source,
        path: RelPath,
        to: PathBuf,
        cx: &mut Context<'_, Self>,
    ) {
        // A save dialog can outlive the comparison that opened it. Admit
        // that comparison again before issuing the original scoped transfer.
        if source.current(self) {
            self.begin_download(source, path, to, cx);
        } else {
            self.download_picker_failed(DownloadFailure::Call(Problem::Gone(String::new())), cx);
        }
    }

    fn download_picker_failed(&mut self, failure: DownloadFailure, cx: &mut Context<'_, Self>) {
        if self.areas.workspace.latest_download.is_none() {
            self.file_downloaded(Err(failure), cx);
        }
    }

    fn begin_download(
        &mut self,
        source: Source,
        path: RelPath,
        to: PathBuf,
        cx: &mut Context<'_, Self>,
    ) {
        let name = path.file_name().unwrap_or_default().to_owned();
        let starting = format!("{} · {name}", self.words().labels().downloading);
        let id = self.areas.toasts.hold(starting, ToastTone::Plain);
        self.areas.workspace.latest_download = Some(id);
        let (scope, origin) = match source {
            Source::Files { scope, origin } => (scope, origin),
            Source::Changes(shown) => (shown.scope, shown.root),
        };
        let (download, mut updates) = Download::new(scope, path, to);
        self.command(Command::Download(download));
        cx.notify();
        let task = cx.spawn(async move |this, cx| {
            while updates.changed().await.is_ok() {
                let status = updates.borrow_and_update().clone();
                let finished = matches!(&status, DownloadStatus::Finished(_));
                if !finished && !origin.current() {
                    continue;
                }
                let handled =
                    this.update(cx, |shell, cx| shell.download_status(id, &name, status, cx));
                if finished || handled.is_err() {
                    return;
                }
            }
            let _gone = this.update(cx, |shell, cx| {
                shell.download_status(
                    id,
                    &name,
                    DownloadStatus::Finished(Err(DownloadFailure::Call(Problem::Unsent))),
                    cx,
                );
            });
        });
        let _replaced = self.areas.workspace.download_tasks.insert(id, task);
    }

    fn download_status(
        &mut self,
        id: u64,
        name: &str,
        status: DownloadStatus,
        cx: &mut Context<'_, Self>,
    ) {
        if matches!(&status, DownloadStatus::Finished(_)) {
            let _completed = self.areas.workspace.download_tasks.remove(&id);
        }
        if self.areas.workspace.latest_download != Some(id) {
            return;
        }
        match status {
            DownloadStatus::Starting => {}
            DownloadStatus::Transferring { written, total } => {
                let labels = self.words().labels();
                let text = format!(
                    "{} · {} / {} {} · {name}",
                    labels.downloading, written.0, total.0, labels.download_bytes
                );
                self.areas.toasts.update_held(id, text);
                cx.notify();
            }
            DownloadStatus::Finished(result) => {
                self.areas.workspace.latest_download = None;
                self.file_downloaded(result, cx);
            }
        }
    }

    /// A download ended: a toast says so.
    fn file_downloaded(&mut self, result: Result<(), DownloadFailure>, cx: &mut Context<'_, Self>) {
        let words = self.words();
        let labels = words.labels();
        let (text, tone) = match result {
            Ok(()) => (labels.download_complete.to_owned(), ToastTone::Ok),
            Err(DownloadFailure::Call(problem)) => (words.problem(&problem), ToastTone::Error),
            Err(DownloadFailure::Inconsistent) => {
                (labels.download_changed.to_owned(), ToastTone::Error)
            }
            Err(DownloadFailure::Local(why)) => (
                format!("{}: {why}", labels.download_failed),
                ToastTone::Error,
            ),
        };
        self.toast(text, tone, cx);
    }
}

/// Where the save dialog starts: the Downloads folder, else home.
#[cfg(not(target_arch = "wasm32"))]
fn start_folder() -> PathBuf {
    dirs::download_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_default()
}

/// A browser has no folders to start in.
#[cfg(target_arch = "wasm32")]
fn start_folder() -> PathBuf {
    PathBuf::new()
}
