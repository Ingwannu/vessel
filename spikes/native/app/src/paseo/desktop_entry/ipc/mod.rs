//! Elect the existing GUI owner and run its local listener outside GPUI.
//! The owner lock spans the GUI's lifetime. A separate startup lock
//! prevents a second process from looking up a listener halfway through bind.

mod frame;
#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod platform;
#[cfg(windows)]
#[path = "windows.rs"]
mod platform;

use std::{
    ffi::OsString,
    fmt::Write as _,
    fs::{File, TryLockError},
    io,
    path::{Path, PathBuf},
    thread,
    time::Duration,
};

use sha2::{Digest, Sha256};
use tokio::{runtime::Builder, sync::watch};

use super::{LaunchEvent, LaunchRequest};

const TRANSFER_TIMEOUT: Duration = Duration::from_secs(2);

/// Keep an ordinary reopen separate from navigation so it cannot discard a
/// queued deep link or invalidate a lookup that is already in flight.
pub(super) struct Publisher {
    navigation: watch::Sender<Option<LaunchRequest>>,
    reopen: watch::Sender<()>,
}

impl Publisher {
    pub(super) fn new(
        navigation: watch::Sender<Option<LaunchRequest>>,
        reopen: watch::Sender<()>,
    ) -> Self {
        Self { navigation, reopen }
    }

    fn publish(&self, event: LaunchEvent) -> bool {
        match event {
            LaunchEvent::Reopen => self.reopen.send(()).is_ok(),
            LaunchEvent::Navigate(request) => self.navigation.send(Some(request)).is_ok(),
        }
    }

    async fn closed(&self) {
        self.navigation.closed().await;
    }
}

pub(super) enum Instance {
    Primary(Option<Owner>),
    Secondary,
}

pub(super) fn start(args: Option<&[OsString]>, publisher: Publisher) -> Instance {
    let result = (|| {
        let scope = platform::scope()?;
        let bootstrap = scope.open_lock("startup")?;
        bootstrap.lock()?;
        let bootstrap = Owner(bootstrap);
        let result = start_locked(&scope, args, publisher);
        drop(bootstrap);
        result
    })();
    match result {
        Ok(instance) => instance,
        Err(_error) => {
            // A missing safe local IPC location must not break an ordinary
            // launch. A contended owner is handled below and never falls back.
            tracing::warn!("GPUI desktop instance forwarding is unavailable");
            Instance::Primary(None)
        }
    }
}

fn start_locked(
    scope: &Scope,
    args: Option<&[OsString]>,
    publisher: Publisher,
) -> io::Result<Instance> {
    let owner = scope.open_lock("owner")?;
    match owner.try_lock() {
        Ok(()) => {
            let owner = Owner(owner);
            let runtime = Builder::new_current_thread().enable_all().build()?;
            let listener = {
                let _entered = runtime.enter();
                platform::listen(scope)?
            };
            drop(
                thread::Builder::new()
                    .name("vessel-gpui-ipc".into())
                    .spawn(move || {
                        runtime.block_on(platform::serve(listener, publisher));
                    })?,
            );
            Ok(Instance::Primary(Some(owner)))
        }
        Err(TryLockError::WouldBlock) => {
            if let Some(args) = args
                && let Err(_error) = forward(scope, args)
            {
                tracing::warn!("GPUI desktop activation could not reach the existing instance");
            }
            Ok(Instance::Secondary)
        }
        Err(TryLockError::Error(error)) => Err(error),
    }
}

fn forward(scope: &Scope, args: &[OsString]) -> io::Result<()> {
    let frame = frame::encode(args)?;
    let runtime = Builder::new_current_thread().enable_all().build()?;
    runtime.block_on(async {
        tokio::time::timeout(TRANSFER_TIMEOUT, platform::forward(scope, &frame)).await??;
        tracing::debug!("GPUI activation queued by the existing process");
        Ok(())
    })
}

pub(super) struct Scope {
    directory: PathBuf,
    key: String,
}

impl Scope {
    fn new(directory: PathBuf, session: &[u8]) -> io::Result<Self> {
        let executable = std::env::current_exe()?;
        let safepath = std::env::var_os("VESSEL_APP_HOME").unwrap_or_default();
        let mut digest = Sha256::new();
        for part in [
            session,
            executable.as_os_str().as_encoded_bytes(),
            safepath.as_encoded_bytes(),
        ] {
            digest.update(part.len().to_be_bytes());
            digest.update(part);
        }
        let mut key = String::with_capacity(24);
        for byte in digest.finalize().iter().take(12) {
            write!(key, "{byte:02x}").map_err(io::Error::other)?;
        }
        Ok(Self { directory, key })
    }

    fn path(&self, suffix: &str) -> PathBuf {
        self.directory.join(format!("{}.{suffix}", self.key))
    }

    fn open_lock(&self, suffix: &str) -> io::Result<File> {
        let path = self.path(suffix);
        platform::check_file(&path)?;
        platform::open_lock(&path)
    }
}

/// Keep election ownership for the lifetime of the mounted root.
#[derive(Debug)]
pub(super) struct Owner(File);

impl Drop for Owner {
    fn drop(&mut self) {
        let _unlocked = self.0.unlock();
    }
}

fn invalid() -> io::Error {
    io::ErrorKind::InvalidData.into()
}

fn remove_previous(path: &Path) -> io::Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}
