//! The local Vessel 1 launcher used only by the GPUI shell's explicit Start action.

use serde::Deserialize;
use std::env;
use std::fs::{self, File};
use std::io::{self, Read as _};
use std::net::{Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use thiserror::Error;
use tokio::net::TcpStream;
use tokio::process::Command;
use vessel_app_link::paseo::transport::LOCAL_PORT;

const PROBE_DEADLINE: Duration = Duration::from_secs(1);
const NODE_PROBE_DEADLINE: Duration = Duration::from_secs(4);
const CLI_DEADLINE: Duration = Duration::from_secs(50);
const MAX_METADATA_BYTES: u64 = 1024 * 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum StartOutcome {
    AlreadyListening,
    AwaitingConnection,
}

#[derive(Debug, Error)]
pub(super) enum StartError {
    #[error("Select a valid local Vessel 1 home and TCP port.")]
    InvalidTarget,
    #[error("Could not determine whether the local port is available.")]
    PortCheck,
    #[error("Could not read the Vessel 1 daemon configuration.")]
    DaemonConfigRead(#[source] io::Error),
    #[error("Could not parse the Vessel 1 daemon configuration.")]
    DaemonConfigParse(#[source] serde_json::Error),
    #[error("The Vessel 1 daemon home is configured for a different listener.")]
    ListenerMismatch,
    #[error("Install Vessel 1 Desktop or configure a built Vessel 1 source checkout.")]
    MissingLauncher,
    #[error("VESSEL_GPUI_VESSEL1_ROOT must be an absolute path to a built Vessel 1 checkout.")]
    InvalidSource,
    #[error("Vessel 1 source requires Node.js 24. Install it or set VESSEL_GPUI_NODE.")]
    MissingNode,
    #[error("Could not inspect the Vessel 1 launcher.")]
    Discovery(#[source] tokio::task::JoinError),
    #[error("Could not run the Vessel 1 CLI.")]
    Spawn(#[source] io::Error),
    #[error("Could not probe the Node.js executable for Vessel 1.")]
    NodeProbe(#[source] io::Error),
    #[error("The Node.js version probe did not respond.")]
    NodeProbeTimedOut(#[source] tokio::time::error::Elapsed),
    #[error("The Vessel 1 start command is still pending. Check the connection or daemon log.")]
    LaunchTimedOut(#[source] tokio::time::error::Elapsed),
    #[error("The Vessel 1 CLI could not start the daemon. See daemon.log in its Vessel 1 home.")]
    LaunchFailed,
}

#[derive(Debug)]
enum Launcher {
    DesktopShim(PathBuf),
    Source { node: PathBuf, cli: PathBuf },
}

impl Launcher {
    fn command(self) -> Command {
        match self {
            Self::DesktopShim(shim) => Command::new(shim),
            Self::Source { node, cli } => {
                let mut command = Command::new(node);
                let _ = command.arg(cli);
                command
            }
        }
    }
}

#[derive(Deserialize)]
struct PersistedConfig {
    daemon: Option<DaemonConfig>,
}

#[derive(Deserialize)]
struct DaemonConfig {
    listen: Option<String>,
}

#[derive(Deserialize)]
struct CliManifest {
    name: String,
    bin: CliBin,
}

#[derive(Deserialize)]
struct CliBin {
    #[serde(rename = "vessel-app")]
    vessel_app: String,
}

fn read_metadata(path: &Path) -> io::Result<Vec<u8>> {
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_file() || metadata.len() > MAX_METADATA_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid metadata file",
        ));
    }
    let mut bytes = Vec::new();
    let size = File::open(path)?
        .take(MAX_METADATA_BYTES.saturating_add(1))
        .read_to_end(&mut bytes)?;
    let size = u64::try_from(size).map_err(io::Error::other)?;
    if size > MAX_METADATA_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "metadata file is too large",
        ));
    }
    Ok(bytes)
}

fn check_listener(home: &Path, port: u16) -> Result<(), StartError> {
    let fallback = format!("127.0.0.1:{LOCAL_PORT}");
    let listen = match read_metadata(&home.join("config.json")) {
        Ok(bytes) => serde_json::from_slice::<PersistedConfig>(&bytes)
            .map_err(StartError::DaemonConfigParse)?
            .daemon
            .and_then(|daemon| daemon.listen)
            .unwrap_or(fallback),
        Err(error) if error.kind() == io::ErrorKind::NotFound => fallback,
        Err(error) => return Err(StartError::DaemonConfigRead(error)),
    };
    // Managed start reads persisted configuration. Starting a different listener
    // would leave the selected client disconnected and could expose another socket.
    if listen == format!("127.0.0.1:{port}") {
        Ok(())
    } else {
        Err(StartError::ListenerMismatch)
    }
}

fn desktop_shim() -> Option<PathBuf> {
    #[cfg(target_os = "linux")]
    let roots = [PathBuf::from("/opt/Vessel")];
    #[cfg(target_os = "macos")]
    let roots = [
        Some(PathBuf::from("/Applications/Vessel.app")),
        dirs::home_dir().map(|home| home.join("Applications/Vessel.app")),
    ]
    .into_iter()
    .flatten();
    #[cfg(windows)]
    let roots = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .map(|path| path.join("Programs/Vessel"));
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    let roots: [PathBuf; 0] = [];

    roots.into_iter().find_map(|root| {
        #[cfg(target_os = "macos")]
        let resources = root.join("Contents/Resources");
        #[cfg(not(target_os = "macos"))]
        let resources = root.join("resources");
        let shim_name = if cfg!(windows) {
            "vessel-app.cmd"
        } else {
            "vessel-app"
        };
        let shim = resources.join("bin").join(shim_name);
        let runner = resources.join("app.asar.unpacked/dist/daemon/node-entrypoint-runner.js");
        (shim.is_file() && runner.is_file() && resources.join("app.asar").is_file()).then_some(shim)
    })
}

fn node_executable() -> Option<PathBuf> {
    if let Some(node) = env::var_os("VESSEL_GPUI_NODE").map(PathBuf::from) {
        return (node.is_absolute() && node.is_file()).then_some(node);
    }
    let paths = env::var_os("PATH")?;
    let program = if cfg!(windows) { "node.exe" } else { "node" };
    env::split_paths(&paths)
        .filter(|entry| entry.is_absolute())
        .map(|entry| entry.join(program))
        .find(|path| path.is_file())
}

fn discover_launcher() -> Result<Launcher, StartError> {
    let Some(root) = env::var_os("VESSEL_GPUI_VESSEL1_ROOT").map(PathBuf::from) else {
        return desktop_shim()
            .map(Launcher::DesktopShim)
            .ok_or(StartError::MissingLauncher);
    };
    if !root.is_absolute() || root.to_str().is_none() {
        return Err(StartError::InvalidSource);
    }
    let manifest = read_metadata(&root.join("packages/cli/package.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<CliManifest>(&bytes).ok())
        .ok_or(StartError::InvalidSource)?;
    let cli = root.join("packages/cli/dist/index.js");
    let supervisor = root.join("packages/server/dist/scripts/supervisor-entrypoint.js");
    // The npm package name is shared with upstream Paseo. The fork's CLI bin
    // mapping distinguishes it from a checkout which would start port 6767.
    if manifest.name != "@getpaseo/cli"
        || manifest.bin.vessel_app != "bin/paseo"
        || !cli.is_file()
        || !supervisor.is_file()
    {
        return Err(StartError::InvalidSource);
    }
    let node = node_executable().ok_or(StartError::MissingNode)?;
    Ok(Launcher::Source { node, cli })
}

async fn check_source_node(launcher: &Launcher) -> Result<(), StartError> {
    let Launcher::Source { node, .. } = launcher else {
        return Ok(());
    };
    let mut command = Command::new(node);
    let _ = command
        .arg("--version")
        .env_remove("NODE_OPTIONS")
        .env_remove("NODE_PATH")
        .env_remove("ELECTRON_RUN_AS_NODE")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    hide_console(&mut command);
    let version = tokio::time::timeout(NODE_PROBE_DEADLINE, command.output())
        .await
        .map_err(StartError::NodeProbeTimedOut)?
        .map_err(StartError::NodeProbe)?;
    if version.status.success()
        && std::str::from_utf8(&version.stdout).is_ok_and(|value| value.starts_with("v24."))
    {
        Ok(())
    } else {
        Err(StartError::MissingNode)
    }
}

#[cfg(windows)]
fn hide_console(command: &mut Command) {
    // The Win32 flag keeps the daemon CLI from opening a console behind GPUI.
    const CREATE_NO_WINDOW: u32 = 134_217_728;
    let _ = command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_console(_: &mut Command) {}

async fn already_listening(port: u16) -> Result<bool, StartError> {
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    match tokio::time::timeout(PROBE_DEADLINE, TcpStream::connect(address)).await {
        Ok(Ok(_)) => Ok(true),
        Ok(Err(error)) if error.kind() == io::ErrorKind::ConnectionRefused => Ok(false),
        Ok(Err(_)) | Err(_) => Err(StartError::PortCheck),
    }
}

/// Checks the local target before delegating startup to the fork's lock-aware CLI.
pub(super) async fn start(home: PathBuf, port: u16) -> Result<StartOutcome, StartError> {
    if !home.is_absolute() || home.to_str().is_none() || port == 0 {
        return Err(StartError::InvalidTarget);
    }
    if already_listening(port).await? {
        return Ok(StartOutcome::AlreadyListening);
    }
    let launch_home = home.clone();
    let launcher = tokio::task::spawn_blocking(move || {
        check_listener(&launch_home, port)?;
        discover_launcher()
    })
    .await
    .map_err(StartError::Discovery)??;
    check_source_node(&launcher).await?;
    if already_listening(port).await? {
        return Ok(StartOutcome::AlreadyListening);
    }

    let mut command = launcher.command();
    // The Windows .cmd shim receives only fixed argv. Pass the operator's
    // home via environment even on Unix, so it never enters shell syntax.
    let _ = command
        .args(["daemon", "start", "--timeout", "30", "--json"])
        .env("VESSEL_APP_HOME", home);
    for name in [
        "VESSEL_APP_HOST",
        "NODE_OPTIONS",
        "NODE_PATH",
        "ELECTRON_RUN_AS_NODE",
        "PASEO_CLI",
    ] {
        let _ = command.env_remove(name);
    }
    let _ = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    hide_console(&mut command);
    // The CLI owns its child and startup timeout. Dropping the desktop's
    // wait never kills the CLI or a detached daemon.
    let status = tokio::time::timeout(CLI_DEADLINE, command.status())
        .await
        .map_err(StartError::LaunchTimedOut)?
        .map_err(StartError::Spawn)?;
    if status.success() {
        Ok(StartOutcome::AwaitingConnection)
    } else {
        Err(StartError::LaunchFailed)
    }
}
