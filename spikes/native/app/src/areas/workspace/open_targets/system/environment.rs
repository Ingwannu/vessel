//! Child-only environment for external editor and file-manager processes.

#[cfg(not(test))]
use std::process::Command;

#[cfg(not(test))]
pub(super) fn external(command: &mut Command) {
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("VESSEL_APP_") {
            let _removed = command.env_remove(name);
        }
    }
    #[cfg(target_os = "linux")]
    appimage::strip(command, |name| std::env::var_os(name));
}

#[cfg(target_os = "linux")]
mod appimage {
    use std::ffi::{OsStr, OsString};
    use std::os::unix::ffi::OsStrExt as _;
    use std::path::{Component, Path, PathBuf};
    use std::process::Command;

    const RUNTIME: [&str; 5] = [
        "APPIMAGE",
        "APPDIR",
        "ARGV0",
        "OWD",
        "APPIMAGE_LIBRARY_PATH",
    ];
    const PATH_LISTS: [&str; 4] = [
        "PATH",
        "LD_LIBRARY_PATH",
        "XDG_DATA_DIRS",
        "GSETTINGS_SCHEMA_DIR",
    ];

    /// Paseo 0.18.1 drops image-owned search paths so a system editor loads
    /// its own support files. Other host entries and their order still matter.
    pub(super) fn strip(command: &mut Command, value: impl Fn(&str) -> Option<OsString>) {
        let image = value("APPIMAGE");
        let directory = value("APPDIR");
        if [&image, &directory]
            .into_iter()
            .all(|value| value.as_ref().is_none_or(|value| value.is_empty()))
        {
            return;
        }
        for name in RUNTIME {
            let _removed = command.env_remove(name);
        }
        let Some(directory) = directory
            .as_deref()
            .and_then(absolute)
            .filter(|dir| dir.parent().is_some())
        else {
            return;
        };
        for name in PATH_LISTS {
            if let Some(current) = value(name) {
                set_paths(command, name, &current, &directory);
            }
        }
    }

    fn set_paths(command: &mut Command, name: &str, current: &OsStr, directory: &Path) {
        let parts = current
            .as_bytes()
            .split(|byte| *byte == b':' || (name == "LD_LIBRARY_PATH" && *byte == b';'));
        let mut removed = false;
        let kept = parts
            .filter(|part| {
                let inside = absolute(OsStr::from_bytes(part))
                    .is_some_and(|part| part.starts_with(directory));
                removed |= inside;
                !inside
            })
            .collect::<Vec<_>>()
            .join(&b':');
        if current.is_empty() || (removed && kept.is_empty()) {
            let _removed = command.env_remove(name);
        } else if removed {
            let _changed = command.env(name, OsStr::from_bytes(&kept));
        }
    }

    fn absolute(path: &OsStr) -> Option<PathBuf> {
        let path = Path::new(path);
        if !path.is_absolute() {
            return None;
        }
        let mut normalized = PathBuf::new();
        for part in path.components() {
            match part {
                Component::RootDir | Component::Normal(_) => normalized.push(part),
                Component::ParentDir => {
                    let _parent = normalized.pop();
                }
                Component::CurDir => {}
                Component::Prefix(_) => return None,
            }
        }
        Some(normalized)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn appimage_launch_drops_only_image_runtime_values_and_paths() {
            let base = [
                ("APPIMAGE", "/fixture/Vessel.AppImage"),
                ("APPDIR", "/fixture/mount/./"),
                (
                    "PATH",
                    "/fixture/mount/usr/bin:/fixture/mount-other/bin:/usr/bin",
                ),
                (
                    "LD_LIBRARY_PATH",
                    "/fixture/mount/lib;/fixture/os/lib:/opt/lib",
                ),
                ("XDG_DATA_DIRS", "/fixture/mount/share"),
                ("GSETTINGS_SCHEMA_DIR", "/fixture/mount/../os/share"),
            ];
            let mut command = Command::new("fixture-editor");
            strip(&mut command, |name| {
                base.iter()
                    .find(|(key, _)| *key == name)
                    .map(|(_, value)| OsString::from(*value))
            });
            let read = |name| {
                command
                    .get_envs()
                    .find(|(key, _)| *key == OsStr::new(name))
                    .map(|(_, value)| value)
            };
            assert_eq!(read("APPIMAGE"), Some(None));
            assert_eq!(read("APPDIR"), Some(None));
            assert_eq!(
                read("PATH"),
                Some(Some(OsStr::new("/fixture/mount-other/bin:/usr/bin")))
            );
            assert_eq!(
                read("LD_LIBRARY_PATH"),
                Some(Some(OsStr::new("/fixture/os/lib:/opt/lib")))
            );
            assert_eq!(read("XDG_DATA_DIRS"), Some(None));
            assert_eq!(read("GSETTINGS_SCHEMA_DIR"), None);
        }
    }
}
