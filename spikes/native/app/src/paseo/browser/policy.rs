//! A Browser address and a preview link have different dispatch authority.

use url::Url;
use vessel_proto::workspace::RelPath;

const MAX_ADDRESS_BYTES: usize = 4096;
const MAX_ANCHOR_BYTES: usize = 128;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Target {
    pub(super) path: RelPath,
    pub(super) anchor: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Link {
    Workspace(Target),
    Browser(Url),
}

/// Only an explicit HTTP(S) address can cross into the OS browser.
/// Reject the lexical authority too because URL canonicalization drops empty userinfo.
pub(super) fn web_address(value: &str) -> Option<Url> {
    let value = value.trim();
    if value.len() > MAX_ADDRESS_BYTES
        || value
            .chars()
            .any(|character| character.is_control() || character == '\\')
    {
        return None;
    }
    let (scheme, rest) = value.split_once("://")?;
    if !(scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https")) {
        return None;
    }
    let authority = rest.split(['/', '?', '#']).next()?;
    if authority.is_empty() || authority.contains('@') {
        return None;
    }
    let url = Url::parse(value).ok()?;
    if !url.has_host() || !url.username().is_empty() || url.password().is_some() {
        return None;
    }
    Some(url)
}

pub(super) fn input_path(value: &str) -> Option<Target> {
    let path = value.parse::<RelPath>().ok()?;
    html_path(&path).then_some(Target { path, anchor: None })
}

fn html_path(path: &RelPath) -> bool {
    path.file_name()
        .and_then(|name| name.rsplit_once('.'))
        .is_some_and(|(_, extension)| {
            extension.eq_ignore_ascii_case("html") || extension.eq_ignore_ascii_case("htm")
        })
}

pub(super) fn anchor(value: &str) -> Option<String> {
    (!value.is_empty() && value.len() <= MAX_ANCHOR_BYTES && !value.chars().any(char::is_control))
        .then(|| value.to_owned())
}

pub(super) fn document_link(value: &str, base: &RelPath) -> Option<Link> {
    if let Some(url) = web_address(value) {
        return Some(Link::Browser(url));
    }
    if value.is_empty()
        || value.len() > MAX_ADDRESS_BYTES
        || value.starts_with("//")
        || value.contains(['\\', ':', '%', '?'])
        || value.trim() != value
        || value.chars().any(char::is_control)
    {
        return None;
    }
    let (path, fragment) = value
        .split_once('#')
        .map_or((value, None), |(file, id)| (file, anchor(id)));
    if path.is_empty() {
        return Some(Link::Workspace(Target {
            path: base.clone(),
            anchor: Some(fragment?),
        }));
    }
    let mut parts = if path.starts_with('/') {
        Vec::new()
    } else {
        base.parts().collect::<Vec<_>>()
    };
    if !path.starts_with('/') {
        let _file = parts.pop();
    }
    for part in path.trim_start_matches('/').split('/') {
        match part {
            "" => return None,
            "." => {}
            ".." => {
                let _parent = parts.pop()?;
            }
            name => parts.push(name),
        }
    }
    let path = parts.join("/").parse::<RelPath>().ok()?;
    html_path(&path).then_some(Link::Workspace(Target {
        path,
        anchor: fragment,
    }))
}
