//! A local named pipe scoped by a per-user, per-session rendezvous. Each
//! primary publishes a fresh pipe name and key under LocalAppData only after
//! binding. Challenge proofs prevent a recycled pipe name from impersonating
//! the primary and keep the key off the pipe.

use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read as _, Write as _},
    os::windows::fs::{MetadataExt as _, OpenOptionsExt as _},
    path::{Component, Path, Prefix},
};

use hmac::{Hmac, KeyInit as _, Mac as _};
use sha2::Sha256;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};
use tokio::{
    io::{AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _},
    net::windows::named_pipe::{ClientOptions, NamedPipeServer, ServerOptions},
};
use uuid::Uuid;

use super::{Publisher, Scope, TRANSFER_TIMEOUT, frame, invalid, remove_previous};

const REPARSE_POINT: u32 = 0x400;
const OPEN_REPARSE_POINT: u32 = 2_097_152;
const NONCE_LEN: usize = 16;
const PROOF_LEN: usize = 32;

pub(super) fn scope() -> io::Result<Scope> {
    // dirs reads FOLDERID_LocalAppData from Windows. Never borrow a shared
    // temp folder, UNC share, configured daemon home, or the install folder.
    let root = dirs::data_local_dir().ok_or_else(invalid)?;
    if !root.is_absolute()
        || !matches!(
            root.components().next(),
            Some(Component::Prefix(prefix)) if matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_))
        )
    {
        return Err(invalid());
    }
    require_directory(&root)?;
    let directory = root.join("Vessel GPUI IPC");
    match fs::create_dir(&directory) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error),
    }
    require_directory(&directory)?;

    let pid = Pid::from_u32(std::process::id());
    let mut system = System::new();
    let _refreshed = system
        .refresh_processes_specifics(ProcessesToUpdate::Some(&[pid]), ProcessRefreshKind::new());
    let session = system
        .process(pid)
        .and_then(sysinfo::Process::session_id)
        .ok_or_else(invalid)?;
    Scope::new(directory, &session.as_u32().to_be_bytes())
}

fn require_directory(path: &Path) -> io::Result<()> {
    let metadata = fs::symlink_metadata(path)?;
    // This is the OS user's ACL boundary. Inherit its ACL directly and refuse
    // junctions/symlinks at the rendezvous instead of publishing into them.
    if !metadata.is_dir() || metadata.file_attributes() & REPARSE_POINT != 0 {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    Ok(())
}

pub(super) fn check_file(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() && metadata.file_attributes() & REPARSE_POINT == 0 => {
            Ok(())
        }
        Ok(_) => Err(io::ErrorKind::PermissionDenied.into()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

pub(super) fn open_lock(path: &Path) -> io::Result<File> {
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .custom_flags(OPEN_REPARSE_POINT)
        .open(path)?;
    regular(&file)?;
    Ok(file)
}

fn regular(file: &File) -> io::Result<()> {
    let metadata = file.metadata()?;
    if !metadata.is_file() || metadata.file_attributes() & REPARSE_POINT != 0 {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    Ok(())
}

pub(super) struct Listener {
    pipe: NamedPipeServer,
    endpoint: Endpoint,
}

struct Endpoint {
    id: Uuid,
    key: [u8; NONCE_LEN],
}

impl Endpoint {
    fn name(&self) -> String {
        format!(r"\\.\pipe\Vessel.Gpui.{}", self.id.simple())
    }

    fn publish(&self, scope: &Scope) -> io::Result<()> {
        let path = scope.path("pipe");
        check_file(&path)?;
        remove_previous(&path)?;
        let mut record = File::create_new(path)?;
        record.write_all(self.id.as_bytes())?;
        record.write_all(&self.key)
    }

    fn read(scope: &Scope) -> io::Result<Self> {
        let path = scope.path("pipe");
        check_file(&path)?;
        let mut record = OpenOptions::new()
            .read(true)
            .custom_flags(OPEN_REPARSE_POINT)
            .open(path)?;
        regular(&record)?;
        let mut id = [0; NONCE_LEN];
        let mut key = [0; NONCE_LEN];
        record.read_exact(&mut id)?;
        record.read_exact(&mut key)?;
        if record.read(&mut [0; 1])? != 0 {
            return Err(invalid());
        }
        Ok(Self {
            id: Uuid::from_bytes(id),
            key,
        })
    }
}

pub(super) fn listen(scope: &Scope) -> io::Result<Listener> {
    let endpoint = Endpoint {
        id: Uuid::new_v4(),
        key: *Uuid::new_v4().as_bytes(),
    };
    let pipe = server_options()
        .first_pipe_instance(true)
        .create(endpoint.name())?;
    endpoint.publish(scope)?;
    Ok(Listener { pipe, endpoint })
}

fn server_options() -> ServerOptions {
    let mut options = ServerOptions::new();
    let _configured = options.max_instances(2).reject_remote_clients(true);
    options
}

pub(super) async fn forward(scope: &Scope, frame: &[u8]) -> io::Result<()> {
    let endpoint = Endpoint::read(scope)?;
    // Tokio's default SECURITY_IDENTIFICATION permits identification only,
    // so an unverified pipe server cannot impersonate this process.
    let mut pipe = ClientOptions::new().open(endpoint.name())?;
    admit_client(&mut pipe, &endpoint.key).await?;
    frame::send(&mut pipe, frame).await
}

pub(super) async fn serve(mut listener: Listener, publisher: Publisher) {
    loop {
        tokio::select! {
            () = publisher.closed() => return,
            result = listener.pipe.connect() => {
                if result.is_err() {
                    return;
                }
            }
        }
        // Keep one listening instance ready before acknowledging this
        // activation. An immediately following launcher can then connect
        // without polling for the previous pipe to be disconnected.
        let Ok(ready) = server_options().create(listener.endpoint.name()) else {
            return;
        };
        let mut pipe = std::mem::replace(&mut listener.pipe, ready);
        let _receipt = tokio::time::timeout(TRANSFER_TIMEOUT, async {
            admit_server(&mut pipe, &listener.endpoint.key).await?;
            frame::receive(&mut pipe, &publisher).await
        })
        .await;
    }
}

async fn admit_client(
    stream: &mut (impl AsyncRead + AsyncWrite + Unpin),
    key: &[u8; NONCE_LEN],
) -> io::Result<()> {
    let client = *Uuid::new_v4().as_bytes();
    stream.write_all(&client).await?;
    let mut server = [0; NONCE_LEN];
    let mut proof = [0; PROOF_LEN];
    let _server_bytes = stream.read_exact(&mut server).await?;
    let _proof_bytes = stream.read_exact(&mut proof).await?;
    mac(key, Proof::Server, &client, &server)?
        .verify_slice(&proof)
        .map_err(|_error| io::Error::from(io::ErrorKind::PermissionDenied))?;
    let proof = mac(key, Proof::Client, &client, &server)?
        .finalize()
        .into_bytes();
    stream.write_all(&proof).await
}

async fn admit_server(
    stream: &mut (impl AsyncRead + AsyncWrite + Unpin),
    key: &[u8; NONCE_LEN],
) -> io::Result<()> {
    let mut client = [0; NONCE_LEN];
    let _client_bytes = stream.read_exact(&mut client).await?;
    let server = *Uuid::new_v4().as_bytes();
    let proof = mac(key, Proof::Server, &client, &server)?
        .finalize()
        .into_bytes();
    stream.write_all(&server).await?;
    stream.write_all(&proof).await?;
    let mut proof = [0; PROOF_LEN];
    let _proof_bytes = stream.read_exact(&mut proof).await?;
    mac(key, Proof::Client, &client, &server)?
        .verify_slice(&proof)
        .map_err(|_error| io::Error::from(io::ErrorKind::PermissionDenied))
}

enum Proof {
    Client,
    Server,
}

fn mac(
    key: &[u8; NONCE_LEN],
    proof: Proof,
    client: &[u8; NONCE_LEN],
    server: &[u8; NONCE_LEN],
) -> io::Result<Hmac<Sha256>> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).map_err(|_error| invalid())?;
    mac.update(match proof {
        Proof::Client => b"vessel-gpui desktop IPC v1 client",
        Proof::Server => b"vessel-gpui desktop IPC v1 server",
    });
    mac.update(client);
    mac.update(server);
    Ok(mac)
}
