//! Translate operator startup options into link configuration. Local daemon
//! credentials and remote identity verification stay in the transport.

use std::{env, ffi::OsString, fs, path::PathBuf};
use vessel_app_link::paseo::transport::{LOCAL_PORT, PaseoAuth, PaseoConfig};

pub(super) fn from_environment() -> Result<PaseoConfig, &'static str> {
    if let Some(endpoint) = read_text("VESSEL_GPUI_ENDPOINT")? {
        return direct(&endpoint);
    }
    let port = local_port(read_text("VESSEL_GPUI_PORT")?.as_deref())?;
    let home = daemon_home(env::var_os("VESSEL_APP_HOME"), dirs::home_dir())?;
    Ok(PaseoConfig::local(port, home))
}

fn direct(endpoint: &str) -> Result<PaseoConfig, &'static str> {
    let server_id = read_text("VESSEL_GPUI_SERVER_ID")?
        .ok_or("Set VESSEL_GPUI_SERVER_ID to the daemon's trusted server ID.")?;
    let auth = match env::var_os("VESSEL_GPUI_PASSWORD_FILE") {
        None => PaseoAuth::None,
        Some(path) => {
            // Paths and transport inputs can disclose credential locations.
            let password = fs::read_to_string(path)
                .map_err(|_source| "Could not read VESSEL_GPUI_PASSWORD_FILE.")?;
            let password = password
                .strip_suffix("\r\n")
                .or_else(|| password.strip_suffix('\n'))
                .unwrap_or(&password);
            PaseoAuth::Password(password.to_owned())
        }
    };
    PaseoConfig::direct(endpoint, &server_id, auth)
        .map_err(|_source| "Check the Paseo WebSocket endpoint and trusted server ID.")
}

fn read_text(key: &str) -> Result<Option<String>, &'static str> {
    match env::var(key) {
        Ok(value) => Ok(Some(value)),
        Err(env::VarError::NotPresent) => Ok(None),
        Err(env::VarError::NotUnicode(_)) => Err("A Paseo startup setting contains invalid text."),
    }
}

fn local_port(value: Option<&str>) -> Result<u16, &'static str> {
    match value {
        None => Ok(LOCAL_PORT),
        Some(value) => value
            .parse::<std::num::NonZeroU16>()
            .map(std::num::NonZeroU16::get)
            .map_err(|_source| "Set VESSEL_GPUI_PORT to a port between 1 and 65535."),
    }
}

fn daemon_home(
    configured: Option<OsString>,
    user_home: Option<PathBuf>,
) -> Result<PathBuf, &'static str> {
    match configured.filter(|value| !value.is_empty()) {
        Some(path) => Ok(path.into()),
        None => user_home
            .map(|path| path.join(".vessel-app"))
            .ok_or("Set VESSEL_APP_HOME to the daemon's state directory."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isolated_daemon_options_keep_port_and_home_explicit() {
        assert_eq!(local_port(None), Ok(7767));
        assert_eq!(local_port(Some("17767")), Ok(17767));
        assert!(local_port(Some("0")).is_err());
        assert!(local_port(Some("65536")).is_err());
        let home = PathBuf::from("isolated-daemon");
        assert_eq!(
            daemon_home(Some(home.clone().into_os_string()), None),
            Ok(home)
        );
        assert!(daemon_home(None, None).is_err());
    }
}
