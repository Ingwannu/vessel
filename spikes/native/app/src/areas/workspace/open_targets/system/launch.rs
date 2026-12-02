//! Platform handoff belongs only to the app runtime. UI fixtures record the
//! same validated request through the injected launcher instead.

use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::process::{Command, Stdio};

use gpui::GraphicalEnvironment;
use vessel_app_kit::ui::App;

use super::super::launcher::Launcher;
use super::{environment, folder};

/// The app's launcher: real programs, GPUI's file manager.
#[derive(Debug, Default)]
pub(crate) struct System;

impl Launcher for System {
    fn start(&self, program: &Path, args: &[OsString]) -> io::Result<()> {
        let mut command = Command::new(program);
        let _args = command
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        environment::external(&mut command);
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt as _;
            let _grouped = command.process_group(0);
        }
        tracing::info!(program = %program.display(), "starting an editor");
        let mut child = command.spawn()?;
        let reaper = std::thread::Builder::new()
            .name("vessel-editor-reaper".to_owned())
            .spawn(move || {
                let _status = child.wait();
            });
        if let Err(error) = reaper {
            // The editor runs; only its exit status goes unread until the
            // app exits.
            tracing::warn!(%error, "no thread to reap an editor's launcher");
        }
        Ok(())
    }

    fn reveal(&self, path: &Path, cx: &App) {
        cx.reveal_path(path);
    }

    fn open_folder(
        &self,
        path: &Path,
        environment: Option<GraphicalEnvironment>,
    ) -> io::Result<()> {
        folder::open(path, environment)
    }

    fn open_forge(&self, url: &vessel_proto::forge::ForgeUrl, cx: &App) {
        cx.open_url(url.as_str());
    }
}
