//! This computer, for Open in editor (ADR 0123): what the rules read from
//! it ([`Computer`]) and how a target is started on it ([`System`]).
//!
//! [Decision Log]
//! - Purpose: start the editor the person chose with the path they chose,
//!   as Paseo's desktop does (`runtime.ts`), and nothing else.
//! - Constraint (the coordinator's ruling on ADR 0123): the program is the
//!   one resolved once for this launch from PATH or the known install
//!   paths; it gets argv, never a shell line; no standard streams; its own
//!   process group; the app's environment without Vessel's own control
//!   variables; reaped off the UI thread. The resolved path is logged, the
//!   environment never.
//! - Choice: `std::process::Command` with `Stdio::null()` for all three
//!   streams, `process_group(0)` on Unix (safe std API), every
//!   `VESSEL_APP_*` variable removed (`main.rs` reads them), and a named
//!   thread that waits on the child. On Windows a `.cmd`/`.bat` goes through
//!   std's batch-file handling (cmd.exe with std's quoting, which refuses an
//!   argument it cannot quote safely: that refusal is the toast). The file
//!   manager's Reveal uses GPUI. A folder handoff uses the same desktop
//!   backends through `folder`, which can return a rejection to the app.
//! - Cost: a reaper thread per editor started, gone when the editor's
//!   launcher exits (most CLIs hand off to a running editor at once).

use std::io;
use std::path::{Path, PathBuf};

use vessel_app_view::open_targets::{Entry, EntryKind, Env, Platform, Probe};

mod environment;
#[cfg(not(test))]
mod folder;
#[cfg(not(test))]
mod launch;

#[cfg(not(test))]
pub(crate) use launch::System;

/// This computer as the rules read it.
#[derive(Debug, Clone)]
pub(crate) struct Computer {
    platform: Platform,
    env: Env,
}

impl Computer {
    /// This computer, with the variables it has now.
    #[cfg_attr(
        test,
        expect(dead_code, reason = "tests read a computer of stub files")
    )]
    pub(crate) fn here() -> Self {
        let var = |name: &str| std::env::var(name).ok();
        Self {
            platform: Platform::current(),
            env: Env {
                path: var("PATH"),
                home: var("HOME").or_else(|| dirs::home_dir()?.into_os_string().into_string().ok()),
                local_app_data: var("LOCALAPPDATA"),
                program_files: var("ProgramFiles"),
            },
        }
    }

    /// This computer read with `env` (tests: a PATH of stub files).
    #[cfg(test)]
    pub(crate) const fn with(platform: Platform, env: Env) -> Self {
        Self { platform, env }
    }
}

impl Probe for Computer {
    fn platform(&self) -> Platform {
        self.platform
    }

    fn env(&self) -> &Env {
        &self.env
    }

    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn is_file(&self, path: &Path) -> bool {
        path.is_file()
    }

    fn entries(&self, dir: &Path) -> io::Result<Vec<Entry>> {
        std::fs::read_dir(dir)?
            .map(|entry| {
                let entry = entry?;
                let kind = entry.file_type().map_or(EntryKind::Other, |kind| {
                    if kind.is_dir() {
                        EntryKind::Directory
                    } else if kind.is_file() {
                        EntryKind::File
                    } else {
                        EntryKind::Other
                    }
                });
                Ok(Entry {
                    name: entry.file_name().to_string_lossy().into_owned(),
                    kind,
                })
            })
            .collect()
    }

    fn canonical(&self, path: &Path) -> io::Result<PathBuf> {
        std::fs::canonicalize(path)
    }
}
