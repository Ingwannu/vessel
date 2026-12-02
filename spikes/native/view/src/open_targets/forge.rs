//! Forge web targets from the node's credential-free checkout origin.

use std::fmt::Write as _;

use vessel_proto::forge::{ForgeKind, ForgeUrl};
use vessel_proto::workspace::{BranchName, OriginRepo, RelPath};

/// A branch or shown file that the header can open explicitly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForgeTarget {
    /// Stable provider identity across different branches and repositories.
    pub site: ForgeSite,
    /// The HTTPS address of the exact target.
    pub url: ForgeUrl,
}

/// A provider offered by the native header, with Paseo's persisted id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForgeSite {
    /// GitHub and verified GitHub Enterprise.
    GitHub,
    /// GitLab.
    GitLab,
    /// Gitea.
    Gitea,
    /// Codeberg.
    Codeberg,
}

impl ForgeSite {
    /// The traced preference id, independent of a particular repository.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::GitHub => "github",
            Self::GitLab => "gitlab",
            Self::Gitea => "gitea",
            Self::Codeberg => "codeberg",
        }
    }

    /// The provider's visible name.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::GitHub => "GitHub",
            Self::GitLab => "GitLab",
            Self::Gitea => "Gitea",
            Self::Codeberg => "Codeberg",
        }
    }

    /// Read a known persisted provider without interpreting an unknown id.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        [Self::GitHub, Self::GitLab, Self::Gitea, Self::Codeberg]
            .into_iter()
            .find(|site| site.id() == id)
    }
}

/// One provider-shaped web target from a trusted origin and checked-out branch.
#[must_use]
pub fn forge_target(
    origin: &OriginRepo,
    branch: &BranchName,
    file: Option<(&RelPath, Option<u32>)>,
) -> Option<ForgeTarget> {
    if branch.as_str() == "HEAD" || file.is_some_and(|(path, _)| path.is_root()) {
        return None;
    }
    let authority = origin.web_host.as_ref().unwrap_or(&origin.host).as_str();
    let host = authority
        .split_once(':')
        .map_or(authority, |(host, _)| host);
    let (site, authority, tree, blob) = match (host, origin.kind) {
        ("github.com" | "ssh.github.com", _) => {
            (ForgeSite::GitHub, "github.com", "/tree/", "/blob/")
        }
        (_, Some(ForgeKind::Github)) => (ForgeSite::GitHub, authority, "/tree/", "/blob/"),
        ("gitlab.com", _) => (ForgeSite::GitLab, "gitlab.com", "/-/tree/", "/-/blob/"),
        ("gitea.com", _) => (
            ForgeSite::Gitea,
            "gitea.com",
            "/src/branch/",
            "/src/branch/",
        ),
        ("codeberg.org", _) => (
            ForgeSite::Codeberg,
            "codeberg.org",
            "/src/branch/",
            "/src/branch/",
        ),
        _ => return None,
    };
    let mut url = format!("https://{authority}/");
    write_path(&mut url, origin.path.as_str());
    url.push_str(if file.is_some() { blob } else { tree });
    write_path(&mut url, branch.as_str());
    if let Some((path, line)) = file {
        url.push('/');
        write_path(&mut url, path.as_str());
        if let Some(line) = line.filter(|line| *line != 0) {
            write!(url, "#L{line}").ok()?;
        }
    }
    Some(ForgeTarget {
        site,
        url: url.parse().ok()?,
    })
}

/// Forge routes keep slash-separated ref/path pieces but escape reserved bytes.
fn write_path(url: &mut String, path: &str) {
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()/".contains(&byte) {
            url.push(char::from(byte));
        } else {
            let _written = write!(url, "%{byte:02X}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forge_targets_use_the_checked_branch_path_and_line_for_each_known_host() {
        for (host, web, tree, blob) in [
            ("ssh.github.com", "github.com", "tree", "blob"),
            ("gitlab.com", "gitlab.com", "-/tree", "-/blob"),
            ("gitea.com", "gitea.com", "src/branch", "src/branch"),
            ("codeberg.org", "codeberg.org", "src/branch", "src/branch"),
        ] {
            let origin = OriginRepo {
                host: host.parse().unwrap(),
                web_host: None,
                path: "team/repo".parse().unwrap(),
                kind: None,
            };
            let branch = "feat/한#12%".parse().unwrap();
            let path = "src/a #?.rs".parse().unwrap();
            assert_eq!(
                forge_target(&origin, &branch, None).unwrap().url.as_str(),
                format!("https://{web}/team/repo/{tree}/feat/%ED%95%9C%2312%25")
            );
            assert_eq!(
                forge_target(&origin, &branch, Some((&path, Some(7))))
                    .unwrap()
                    .url
                    .as_str(),
                format!(
                    "https://{web}/team/repo/{blob}/feat/%ED%95%9C%2312%25/src/a%20%23%3F.rs#L7"
                )
            );
        }
        let origin = OriginRepo {
            host: "gitlab.com.example.invalid".parse().unwrap(),
            web_host: None,
            path: "team/repo".parse().unwrap(),
            kind: None,
        };
        assert!(forge_target(&origin, &"main".parse().unwrap(), None).is_none());
    }

    #[test]
    fn a_verified_alias_opens_the_origin_fork_and_an_unverified_alias_is_refused() {
        let mut origin = OriginRepo {
            host: "github-work".parse().unwrap(),
            web_host: Some("github.com".parse().unwrap()),
            path: "fork-owner/repo".parse().unwrap(),
            kind: Some(ForgeKind::Github),
        };
        let branch = "feature/only-on-fork".parse().unwrap();
        let path = "src/view.rs".parse().unwrap();
        let url = forge_target(&origin, &branch, Some((&path, Some(7)))).unwrap();
        assert_eq!(
            url.url.as_str(),
            "https://github.com/fork-owner/repo/blob/feature/only-on-fork/src/view.rs#L7"
        );
        origin.omit_verified_web_host();
        assert!(forge_target(&origin, &branch, None).is_none());
    }
}
