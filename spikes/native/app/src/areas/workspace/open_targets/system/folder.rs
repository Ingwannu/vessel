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

#[cfg(target_os = "macos")]
fn handoff(path: &Path, environment: Option<GraphicalEnvironment>) -> io::Result<()> {
    let mut command = std::process::Command::new("/usr/bin/open");
    let _separator = command.arg("--");
    run(command, path, environment)
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn handoff(path: &Path, environment: Option<GraphicalEnvironment>) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt as _;

    // An explicit folder launch can start in a checkout's working directory.
    // Keep that directory and relative PATH entries out of the desktop lookup.
    let root = path.canonicalize()?;
    let search = std::env::var_os("PATH").unwrap_or_else(|| "/usr/bin:/bin".into());
    let mut dirs = Vec::new();
    for directory in std::env::split_paths(&search).filter(|dir| dir.is_absolute()) {
        if let Ok(directory) = directory.canonicalize()
            && !directory.starts_with(&root)
        {
            dirs.push(directory);
        }
    }
    let program = dirs
        .iter()
        .find_map(|dir| {
            let path = dir.join("xdg-open").canonicalize().ok()?;
            let metadata = path.metadata().ok()?;
            (!path.starts_with(&root)
                && metadata.is_file()
                && metadata.permissions().mode() & 0o111 != 0)
                .then_some(path)
        })
        .ok_or(io::ErrorKind::NotFound)?;
    let mut command = std::process::Command::new(program);
    let _path = command.env(
        "PATH",
        std::env::join_paths(dirs).map_err(io::Error::other)?,
    );
    run(command, path, environment)
}

#[cfg(any(target_os = "linux", target_os = "freebsd", target_os = "macos"))]
fn run(
    mut command: std::process::Command,
    path: &Path,
    environment: Option<GraphicalEnvironment>,
) -> io::Result<()> {
    use std::process::Stdio;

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
