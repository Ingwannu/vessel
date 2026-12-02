//! A directory spelling in assistant Markdown. Parsing grants no disk access.

use std::path::{Component, Path, PathBuf, Prefix};

use super::{decoded, starts_with_ignore_case};

/// An explicit absolute or home-relative folder link, as in Paseo's path opener.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssistantFolder {
    path: PathBuf,
    home_relative: bool,
}

impl AssistantFolder {
    /// Accept folder spelling (a trailing separator), never a file or line link.
    /// An authored href is encoded. Prose and inline code keep literal `%` bytes.
    /// A drive-based workspace names Windows syntax even on a POSIX client.
    #[must_use]
    pub fn parse(text: &str, authored: bool, windows_workspace: bool) -> Option<Self> {
        let text = text.trim();
        if !authored && !text.ends_with(['/', '\\']) {
            return None;
        }
        if text.contains(['#', '?']) || text.chars().any(char::is_control) {
            return None;
        }
        let uri = starts_with_ignore_case(text, "file://");
        let raw = if uri {
            let (host, _) = text.get("file://".len()..)?.split_once('/')?;
            if !host.is_empty() && !host.eq_ignore_ascii_case("localhost") {
                return None;
            }
            text.get("file://".len().saturating_add(host.len())..)?
        } else {
            text
        };
        let decoded = if authored || uri {
            decoded(raw)?
        } else {
            raw.to_owned()
        };
        Self::folder(decoded, uri, windows_workspace)
    }

    /// The recorded workspace uses drive letters rather than POSIX roots.
    #[must_use]
    pub fn windows_workspace(root: &Path) -> bool {
        root.to_str()
            .is_some_and(|root| drive_path(root.strip_prefix(r"\\?\").unwrap_or(root)))
    }

    fn folder(decoded: String, uri: bool, windows_workspace: bool) -> Option<Self> {
        let spelling = if windows_workspace {
            decoded.replace('\\', "/")
        } else {
            decoded
        };
        if !spelling.ends_with('/')
            || spelling.starts_with("//")
            || spelling.contains('\\')
            || spelling.chars().any(char::is_control)
        {
            return None;
        }
        if !uri && let Some(relative) = spelling.strip_prefix("~/") {
            return Some(Self {
                path: normalize(Path::new(relative), false)?,
                home_relative: true,
            });
        }
        let path = absolute_folder(&spelling, windows_workspace)?;
        // Paseo treats the bare separator as the workspace root.
        let _parent = path.parent()?;
        Some(Self {
            path,
            home_relative: false,
        })
    }

    /// The local absolute path using the host's own home, once it is authorized.
    #[must_use]
    pub fn on_computer(&self, home: Option<&Path>) -> Option<PathBuf> {
        if self.home_relative {
            let home = home.filter(|home| home.is_absolute())?;
            return Some(home.join(&self.path));
        }
        self.path.is_absolute().then(|| self.path.clone())
    }

    /// An absolute link to the known checkout can be excluded without probing.
    #[must_use]
    pub fn inside(&self, root: &Path) -> bool {
        !self.home_relative && self.path.starts_with(root)
    }

    /// The path from the link for the error toast, before local home expansion.
    #[must_use]
    pub fn label(&self) -> String {
        if self.home_relative {
            format!("~/{}", self.path.display())
        } else {
            self.path.display().to_string()
        }
    }
}

fn drive_path(path: &str) -> bool {
    matches!(path.as_bytes(), [drive, b':', b'/' | b'\\', ..] if drive.is_ascii_alphabetic())
}

fn absolute_folder(spelling: &str, windows_workspace: bool) -> Option<PathBuf> {
    let spelling = spelling
        .strip_prefix('/')
        .filter(|path| windows_workspace && drive_path(path))
        .unwrap_or(spelling);
    let path = Path::new(spelling);
    if windows_workspace && drive_path(spelling) && !cfg!(windows) {
        // This can describe a remote Windows folder for refusal. A POSIX
        // client can never convert this spelling into a local absolute path.
        let drive = spelling.get(..2)?;
        let tail = normalize(Path::new(spelling.get(2..)?), true)?;
        return Some(PathBuf::from(format!("{drive}{}", tail.display())));
    }
    if (windows_workspace && drive_path(spelling) && path.is_absolute())
        || (!windows_workspace && spelling.starts_with('/'))
    {
        return normalize(path, true);
    }
    None
}

fn normalize(path: &Path, rooted: bool) -> Option<PathBuf> {
    let mut normalized = PathBuf::new();
    for part in path.components() {
        match part {
            Component::Prefix(prefix) if matches!(prefix.kind(), Prefix::Disk(_)) && rooted => {
                normalized.push(part);
            }
            Component::RootDir if rooted => normalized.push(part),
            Component::Normal(name) if !cfg!(windows) || !name.to_string_lossy().contains(':') => {
                normalized.push(name);
            }
            Component::CurDir => {}
            Component::ParentDir if normalized.pop() => {}
            Component::Prefix(_)
            | Component::RootDir
            | Component::ParentDir
            | Component::Normal(_) => {
                return None;
            }
        }
    }
    Some(normalized)
}

#[cfg(all(test, not(windows)))]
mod tests {
    use super::AssistantFolder;

    #[test]
    fn a_slash_prefixed_drive_folder_follows_the_workspace_path_syntax() {
        let href = "/E:/example/guide%20folder/";
        let windows = AssistantFolder::parse(href, true, true).unwrap();
        assert_eq!(windows.label(), "E:/example/guide folder");
        assert!(windows.on_computer(None).is_none());
        let posix = AssistantFolder::parse(href, true, false).unwrap();
        assert_eq!(
            posix.on_computer(None).unwrap().to_str(),
            Some("/E:/example/guide folder")
        );
        assert!(AssistantFolder::parse("/E:/example/readme.md#L7", true, true).is_none());
    }
}
