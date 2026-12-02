//! Decode only desktop navigation inputs. URI segments are opaque identifiers,
//! while argv can carry a directory belonging to this desktop's filesystem.

use std::{ffi::OsString, path::Path};

use vessel_app_link::paseo::projects::{DirectoryPath, HostId};

use super::agent::AgentId;

const ASSOCIATION: &str = "vessel-gpui";
const ELECTRON_SCHEME: &str = "vessel-app";
const MAX_URI_BYTES: usize = 8_192;

/// Untrusted input reduced to the actions the shell permits at launch.
#[derive(Clone, Debug)]
pub(in crate::paseo) enum LaunchRequest {
    /// A local filesystem directory to register on the local daemon.
    Project(DirectoryPath),
    /// An existing agent to find on its exact registered daemon.
    Agent(AgentTarget),
}

/// The server and agent IDs must travel together through navigation.
#[derive(Clone, Debug)]
pub(in crate::paseo) struct AgentTarget {
    pub(super) host: HostId,
    pub(super) agent: AgentId,
}

impl AgentTarget {
    /// Validate identities at either entrypoint without rewriting their values.
    pub(super) fn from_ids(host: String, agent: String) -> Option<Self> {
        if host.chars().any(char::is_control) {
            return None;
        }
        Some(Self {
            host: HostId::try_from(host).ok()?,
            agent: AgentId::try_from(agent).ok()?,
        })
    }
}

pub(super) fn argv(args: impl IntoIterator<Item = OsString>) -> Option<LaunchRequest> {
    let mut args = args.into_iter().filter(|arg| !finder_process_serial(arg));
    let first = args.next()?;
    let second = args.next();
    // Registry handlers pass one URI. Refuse mixed forms so extra arguments
    // created by OS quoting cannot turn an invalid URI into a project action.
    match (first.to_str()?, second.as_deref(), args.next()) {
        ("--open-project", Some(path), None) => project(Path::new(path)),
        (value, None, None) => {
            agent(value, SchemeSource::Argv).or_else(|| project(Path::new(value)))
        }
        _ => None,
    }
}

fn finder_process_serial(arg: &std::ffi::OsStr) -> bool {
    cfg!(target_os = "macos") && arg.to_str().is_some_and(|text| text.starts_with("-psn_"))
}

fn project(path: &Path) -> Option<LaunchRequest> {
    let text = path.to_str()?;
    if text.contains('\0') || !local_absolute(path) || !path.is_dir() {
        return None;
    }
    let path = DirectoryPath::try_from(text.to_owned()).ok()?;
    Some(LaunchRequest::Project(path))
}

#[cfg(not(windows))]
fn local_absolute(path: &Path) -> bool {
    path.is_absolute()
}

#[cfg(windows)]
fn local_absolute(path: &Path) -> bool {
    use std::path::{Component, Prefix};

    // A UNC or device path can initiate network I/O or access a device during
    // validation itself. The entrypoint only accepts normal drive paths.
    path.is_absolute()
        && matches!(
            path.components().next(),
            Some(Component::Prefix(prefix)) if matches!(prefix.kind(), Prefix::Disk(_))
        )
}

pub(super) fn association(uri: &str) -> Option<LaunchRequest> {
    agent(uri, SchemeSource::Association)
}

#[derive(Clone, Copy)]
enum SchemeSource {
    Argv,
    Association,
}

fn agent(uri: &str, source: SchemeSource) -> Option<LaunchRequest> {
    if uri.len() > MAX_URI_BYTES
        || uri.bytes().any(|byte| byte.is_ascii_control())
        || uri.contains(['?', '#', '\\'])
    {
        return None;
    }
    let (scheme, address) = uri.split_once("://")?;
    if !(scheme.eq_ignore_ascii_case(ASSOCIATION)
        || matches!(source, SchemeSource::Argv) && scheme.eq_ignore_ascii_case(ELECTRON_SCHEME))
    {
        return None;
    }
    // Check the entire authority to reject userinfo, ports, and alternate hosts.
    let mut segments = address.strip_prefix("h/")?.split('/');
    let (host, Some("agent"), agent, None) = (
        segments.next()?,
        segments.next(),
        segments.next()?,
        segments.next(),
    ) else {
        return None;
    };
    AgentTarget::from_ids(decode_segment(host)?, decode_segment(agent)?).map(LaunchRequest::Agent)
}

fn decode_segment(segment: &str) -> Option<String> {
    let mut raw = segment.bytes();
    let mut decoded = Vec::with_capacity(segment.len());
    while let Some(byte) = raw.next() {
        decoded.push(match byte {
            b'%' => {
                let high = char::from(raw.next()?).to_digit(16)?;
                let low = char::from(raw.next()?).to_digit(16)?;
                u8::try_from((high << 4) | low).ok()?
            }
            _ => byte,
        });
    }
    let decoded = String::from_utf8(decoded).ok()?;
    let value = decoded.trim();
    // The fork encodes slashes and spaces inside IDs. A decoded value is
    // never reinterpreted as a route or passed to a filesystem API.
    if decoded.chars().any(char::is_control) || matches!(value, "" | "." | "..") {
        return None;
    }
    Some(value.to_owned())
}
