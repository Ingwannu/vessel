//! Passive web authority for a simple SSH alias in the node account's config.
//! Never invoke `ssh -G`: `Match exec` can run commands during evaluation.

use std::io::Read as _;
use std::path::Path;

use vessel_proto::forge::ForgeHost;

const MAX_BYTES: usize = 65_536;

pub(super) fn ssh_origin(address: &str) -> bool {
    let address = address.trim();
    address.split_once("://").map_or_else(
        || {
            address.split_once(':').is_some_and(|(authority, _)| {
                authority.contains('@') && !authority.contains(['/', '\\'])
            })
        },
        |(scheme, _)| scheme.eq_ignore_ascii_case("ssh"),
    )
}

pub(super) async fn read(home: &Path, alias: &ForgeHost) -> Option<ForgeHost> {
    if !home.is_absolute() {
        return None;
    }
    let folder = home.join(".ssh");
    let alias = alias.clone();
    tokio::task::spawn_blocking(move || {
        let path = folder.join("config");
        let (dir, metadata) = (
            folder.symlink_metadata().ok()?,
            path.symlink_metadata().ok()?,
        );
        let limit = u64::try_from(MAX_BYTES).ok()?;
        if !dir.is_dir() || !metadata.is_file() || metadata.len() > limit {
            return None;
        }
        let file = std::fs::File::open(path).ok()?;
        if !file.metadata().ok()?.is_file() {
            return None;
        }
        let mut text = String::new();
        let _read = file
            .take(limit.saturating_add(1))
            .read_to_string(&mut text)
            .ok()?;
        if text.len() > MAX_BYTES {
            return None;
        }
        configured_host(&text, &alias)
    })
    .await
    .ok()
    .flatten()
}

fn configured_host(text: &str, alias: &ForgeHost) -> Option<ForgeHost> {
    let mut matches = true;
    let mut explicitly_named = false;
    let mut hostname = None;
    for line in text.lines() {
        let line = line.split('#').next()?.trim();
        if line.is_empty() {
            continue;
        }
        let (name, value) = line.split_once(|c: char| c.is_ascii_whitespace() || c == '=')?;
        let value = value.trim_start_matches(|c: char| c.is_ascii_whitespace() || c == '=');
        match name.to_ascii_lowercase().as_str() {
            "host" => {
                let mut patterns = value.split_ascii_whitespace();
                if patterns.clone().next().is_none()
                    || patterns.clone().any(|pattern| {
                        pattern != "*" && pattern.contains(['*', '?', '!', '"', '\\'])
                    })
                {
                    return None;
                }
                let literal = patterns
                    .clone()
                    .any(|pattern| pattern.eq_ignore_ascii_case(alias.as_str()));
                explicitly_named |= literal;
                matches = literal || patterns.any(|pattern| pattern == "*");
            }
            "hostname" if matches && hostname.is_none() => {
                let name = if let Some(quoted) = value.strip_prefix('"') {
                    quoted.strip_suffix('"')?
                } else {
                    value
                };
                let name = name.trim_end_matches('.');
                if name.contains(':') {
                    return None;
                }
                let parsed: ForgeHost = name.to_ascii_lowercase().parse().ok()?;
                hostname = Some(parsed);
            }
            "canonicalizehostname" if matches && !value.eq_ignore_ascii_case("no") => return None,
            "hostname"
            | "canonicalizehostname"
            | "user"
            | "port"
            | "identityfile"
            | "identitiesonly"
            | "identityagent"
            | "addkeystoagent"
            | "usekeychain"
            | "proxyjump"
            | "proxycommand"
            | "serveraliveinterval"
            | "serveralivecountmax"
            | "stricthostkeychecking"
            | "userknownhostsfile" => {}
            _ => return None,
        }
    }
    hostname.filter(|host| explicitly_named && host != alias)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_alias_must_be_literal_and_lookup_never_evaluates_dynamic_config() {
        let alias = "github-work".parse().unwrap();
        let host = |text: &str| configured_host(text, &alias).map(|host| host.as_str().to_owned());
        assert_eq!(
            host("Host github-home github-work\n HostName GitHub.com.\n Host *\n User git"),
            Some("github.com".to_owned())
        );
        assert_eq!(
            host("Host *\n HostName first.example\n Host github-work\n HostName github.com"),
            Some("first.example".to_owned())
        );
        for text in [
            "Host *\n HostName github.com",
            "Host github-work\n HostName %h.example",
            "Host github-work\n HostName github.com\n Include config.d/*.conf",
            "Host github-work\n HostName github.com\n Match exec never-run-me",
            "Host github-work\n HostName github.com\n CanonicalizeHostname yes",
            "Host github-work !github-work\n HostName github.com",
        ] {
            assert_eq!(host(text), None, "{text}");
        }
    }

    #[test]
    fn scp_and_ssh_origins_alone_can_consult_the_alias_config() {
        assert!(ssh_origin("git@github-work:fork/repo.git"));
        assert!(ssh_origin("ssh://git@github-work:2222/fork/repo.git"));
        assert!(!ssh_origin("https://github-work/fork/repo.git"));
        assert!(!ssh_origin("/fixture/git@github-work:fork/repo.git"));
    }
}
