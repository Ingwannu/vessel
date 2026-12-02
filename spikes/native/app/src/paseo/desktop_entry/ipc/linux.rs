//! A pathname Unix socket in the owner's protected runtime directory. Its
//! inode can be recovered only by the process that holds the owner lock.

use std::{
    fs::{self, DirBuilder, File},
    io,
    os::unix::fs::{DirBuilderExt as _, FileTypeExt as _, MetadataExt as _},
    path::{Path, PathBuf},
};

use tokio::net::{UnixListener, UnixStream};

use super::{Publisher, Scope, TRANSFER_TIMEOUT, frame, invalid, remove_previous};

pub(super) fn scope() -> io::Result<Scope> {
    let uid = rustix::process::geteuid().as_raw();
    let root = dirs::runtime_dir().unwrap_or_else(|| PathBuf::from(format!("/run/user/{uid}")));
    require_private_directory(&root, uid)?;
    let directory = root.join("vessel-gpui");
    match DirBuilder::new().mode(0o700).create(&directory) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error),
    }
    require_private_directory(&directory, uid)?;
    let display = std::env::var_os("WAYLAND_DISPLAY")
        .filter(|value| !value.is_empty())
        .or_else(|| std::env::var_os("DISPLAY").filter(|value| !value.is_empty()))
        .ok_or_else(invalid)?;
    Scope::new(directory, display.as_encoded_bytes())
}

fn require_private_directory(path: &Path, uid: u32) -> io::Result<()> {
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_dir() || metadata.uid() != uid || metadata.mode() & 0o777 != 0o700 {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    Ok(())
}

pub(super) fn check_file(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => private_file(&metadata),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn private_file(metadata: &fs::Metadata) -> io::Result<()> {
    if !metadata.is_file()
        || metadata.uid() != rustix::process::geteuid().as_raw()
        || metadata.mode() & 0o077 != 0
    {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    Ok(())
}

pub(super) fn open_lock(path: &Path) -> io::Result<File> {
    // The checked directory excludes other UIDs. O_NOFOLLOW also protects the
    // lock operation if another process under this account replaces the leaf.
    use rustix::fs::{Mode, OFlags};

    let descriptor = rustix::fs::open(
        path,
        OFlags::RDWR | OFlags::CREATE | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK,
        Mode::RUSR | Mode::WUSR,
    )?;
    let file = File::from(descriptor);
    private_file(&file.metadata()?)?;
    Ok(file)
}

pub(super) fn listen(scope: &Scope) -> io::Result<UnixListener> {
    let path = scope.path("sock");
    match fs::symlink_metadata(&path) {
        Ok(metadata)
            if metadata.file_type().is_socket()
                && metadata.uid() == rustix::process::geteuid().as_raw() =>
        {
            remove_previous(&path)?;
        }
        Ok(_) => return Err(io::ErrorKind::PermissionDenied.into()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    UnixListener::bind(path)
}

pub(super) async fn forward(scope: &Scope, frame: &[u8]) -> io::Result<()> {
    let mut stream = UnixStream::connect(scope.path("sock")).await?;
    check_peer(&stream)?;
    frame::send(&mut stream, frame).await
}

pub(super) async fn serve(listener: UnixListener, publisher: Publisher) {
    loop {
        let mut stream = tokio::select! {
            () = publisher.closed() => return,
            result = listener.accept() => {
                let Ok((stream, _address)) = result else {
                    return;
                };
                stream
            }
        };
        if check_peer(&stream).is_ok() {
            let _receipt =
                tokio::time::timeout(TRANSFER_TIMEOUT, frame::receive(&mut stream, &publisher))
                    .await;
        }
    }
}

fn check_peer(stream: &UnixStream) -> io::Result<()> {
    if stream.peer_cred()?.uid() != rustix::process::geteuid().as_raw() {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    Ok(())
}
