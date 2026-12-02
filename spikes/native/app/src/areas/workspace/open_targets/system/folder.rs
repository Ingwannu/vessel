//! Report acceptance by the platform's directory opener. Its result is
//! the handoff to the desktop, independent of the window it may reuse.

use std::io;
use std::path::Path;

use gpui::GraphicalEnvironment;

pub(super) fn open(path: &Path, environment: Option<GraphicalEnvironment>) -> io::Result<()> {
    if !path.is_absolute() {
        return Err(io::Error::from(io::ErrorKind::InvalidInput));
    }
    // Keep directory semantics at dispatch even if this path changes after
    // the earlier metadata lookup. A trailing separator refuses a plain file.
    let directory = path.join("");
    if !directory.metadata()?.is_dir() {
        return Err(io::Error::from(io::ErrorKind::NotADirectory));
    }
    handoff(&directory, environment)
}

#[cfg(windows)]
fn handoff(path: &Path, _environment: Option<GraphicalEnvironment>) -> io::Result<()> {
    // The enabled feature uses ShellExecuteExW and reports its error. The
    // crate's generic Windows command fallback cannot report shell acceptance.
    open::that_detached(path)
}

#[cfg(any(target_os = "linux", target_os = "freebsd", target_os = "macos"))]
fn handoff(path: &Path, environment: Option<GraphicalEnvironment>) -> io::Result<()> {
    use std::process::{Command, Stdio};

    let mut command = if cfg!(target_os = "macos") {
        let mut command = Command::new("/usr/bin/open");
        let _separator = command.arg("--");
        command
    } else {
        Command::new("xdg-open")
    };
    super::environment::external(&mut command);
    if let Some(environment) = environment {
        environment.apply_to(&mut command);
    }
    let status = command
        .arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "desktop folder opener exited with {status}"
        )))
    }
}

#[cfg(not(any(
    windows,
    target_os = "linux",
    target_os = "freebsd",
    target_os = "macos"
)))]
fn handoff(_path: &Path, _environment: Option<GraphicalEnvironment>) -> io::Result<()> {
    Err(io::Error::from(io::ErrorKind::Unsupported))
}
