//! Selects the daemon and resolves loopback credentials from its own home.

use std::fmt;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use url::{Host, Url};

use super::PaseoError;

/// Default TCP port of the Vessel 1.0 daemon.
pub const LOCAL_PORT: u16 = 7767;
const LOCAL_METADATA_MAX: u64 = 16 * 1024;

/// Explicit authentication for a direct socket. Passwords are never shown in Debug.
pub enum PaseoAuth {
    /// The listener or existing route admits the connection itself.
    None,
    /// Send this password in the native Paseo hello.
    Password(String),
}

impl fmt::Debug for PaseoAuth {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::None => formatter.write_str("None"),
            Self::Password(_) => formatter.write_str("Password([redacted])"),
        }
    }
}

/// Fixed target and its authority. The shell supplies the selected daemon home explicitly.
#[derive(Debug)]
pub struct PaseoConfig(Target);

#[derive(Debug)]
enum Target {
    Local {
        port: u16,
        home: PathBuf,
    },
    Direct {
        url: Url,
        server_id: String,
        auth: PaseoAuth,
    },
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub(super) enum Credential {
    Password { password: String },
    LocalCredential { token: String },
}

pub(super) struct Prepared {
    pub(super) url: Url,
    pub(super) expected: String,
    pub(super) auth: Option<Credential>,
}

impl PaseoConfig {
    /// Connect to the numeric loopback listener and verify the daemon home's server ID.
    /// The credential is refreshed per attempt and sent only for the listener in `paseo.pid`.
    #[must_use]
    pub fn local(port: u16, daemon_home: PathBuf) -> Self {
        Self(Target::Local {
            port,
            home: daemon_home,
        })
    }

    /// Connect to an explicitly trusted endpoint using its expected daemon ID.
    ///
    /// # Errors
    /// Rejects invalid IDs, URL credentials, and cleartext endpoints outside loopback.
    pub fn direct(
        url: &str,
        expected_server_id: &str,
        auth: PaseoAuth,
    ) -> Result<Self, PaseoError> {
        let mut url = Url::parse(url).map_err(|_redacted| PaseoError::InvalidTarget)?;
        let mut local = is_loopback(&url);
        if url.scheme() == "ws" && matches!(url.host(), Some(Host::Domain("localhost"))) {
            // Never pass a password to an address obtained by resolving localhost through DNS.
            url.set_host(Some("127.0.0.1"))
                .map_err(|_redacted| PaseoError::InvalidTarget)?;
            local = true;
        }
        if !matches!(url.scheme(), "ws" | "wss")
            || url.host().is_none()
            || url.port() == Some(0)
            || (url.scheme() == "ws" && !local)
            || !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
            || url.path() != "/ws"
        {
            return Err(PaseoError::InvalidTarget);
        }
        let server_id = server_id(expected_server_id)?;
        Ok(Self(Target::Direct {
            url,
            server_id,
            auth,
        }))
    }

    pub(super) const fn accepts_rotated_credential(&self) -> bool {
        matches!(&self.0, Target::Local { .. })
    }

    pub(super) async fn prepare(&self) -> Result<Prepared, PaseoError> {
        match &self.0 {
            Target::Local { port, home } => {
                let port = *port;
                let home = home.clone();
                tokio::task::spawn_blocking(move || local_target(port, &home))
                    .await
                    .map_err(|_redacted| PaseoError::ConnectFailed)?
            }
            Target::Direct {
                url,
                server_id,
                auth,
            } => Ok(Prepared {
                url: url.clone(),
                expected: server_id.clone(),
                auth: match auth {
                    PaseoAuth::None => None,
                    PaseoAuth::Password(password) => Some(Credential::Password {
                        password: password.clone(),
                    }),
                },
            }),
        }
    }
}

fn is_loopback(url: &Url) -> bool {
    match url.host() {
        Some(Host::Ipv4(ip)) => ip.is_loopback(),
        Some(Host::Ipv6(ip)) => ip.is_loopback(),
        Some(Host::Domain(_)) | None => false,
    }
}

fn local_target(port: u16, home: &Path) -> Result<Prepared, PaseoError> {
    if port == 0 {
        return Err(PaseoError::InvalidTarget);
    }
    let url = Url::parse(&format!("ws://127.0.0.1:{port}/ws"))
        .map_err(|_redacted| PaseoError::InvalidTarget)?;
    let identity = read_metadata(&home.join("server-id")).ok_or(PaseoError::IdentityUnavailable)?;
    let expected =
        server_id(identity.trim()).map_err(|_redacted| PaseoError::IdentityUnavailable)?;
    let auth = local_credential(home, port).map(|token| Credential::LocalCredential { token });
    Ok(Prepared {
        url,
        expected,
        auth,
    })
}

pub(in crate::paseo) fn server_id(input: &str) -> Result<String, PaseoError> {
    if input.is_empty()
        || input.len() > 256
        || input.trim() != input
        || input.chars().any(char::is_control)
    {
        return Err(PaseoError::InvalidTarget);
    }
    Ok(input.to_owned())
}

#[derive(Deserialize)]
struct PidLock {
    listen: String,
}

fn local_credential(home: &Path, port: u16) -> Option<String> {
    let lock = read_metadata(&home.join("paseo.pid"))?;
    let PidLock { listen } = serde_json::from_str(&lock).ok()?;
    if !matches_listener(&listen, port) {
        return None;
    }
    let token = read_metadata(&home.join("local-credential"))?;
    let token = token.trim();
    (token.len() == 43
        && token
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_'))
    .then(|| token.to_owned())
}

fn matches_listener(listen: &str, port: u16) -> bool {
    // V1 normalizes loopback and wildcard spellings to the same local listener.
    let Some((host, listen_port)) = listen.trim().rsplit_once(':') else {
        return false;
    };
    matches!(
        host,
        "127.0.0.1" | "localhost" | "0.0.0.0" | "[::1]" | "[::]"
    ) && listen_port.parse::<u16>().ok() == Some(port)
}

fn read_metadata(path: &Path) -> Option<String> {
    if !path.metadata().ok()?.is_file() {
        return None;
    }
    let file = File::open(path).ok()?;
    let mut content = String::new();
    let read = file
        .take(LOCAL_METADATA_MAX)
        .read_to_string(&mut content)
        .ok()?;
    (u64::try_from(read).ok()? < LOCAL_METADATA_MAX).then_some(content)
}
