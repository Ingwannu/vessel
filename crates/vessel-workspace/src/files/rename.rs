//! The Files rename uses the checked workspace entries on both paths. In
//! a registered checkout the same literal paths also select its Git index.
//! Git owns the move of tracked entries so staged content and unstaged
//! edits retain their separate places.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use vessel_proto::workspace::RelPath;

use super::{FileError, blocking};
use crate::git::{Git, GitError, gitfile};
use crate::paths::{PathError, Root, Target};

/// Whether the registry expects this Files root to have a Git checkout.
#[derive(Debug, Clone, Copy)]
pub enum RenameGit<'a> {
    /// There is no Git runner available for this ordinary folder.
    Plain,
    /// The folder may have been initialized since it was registered.
    Detect(&'a Git),
    /// Losing the registered checkout is a conflict.
    Registered(&'a Git),
}

/// Move `from` to `to`. A checkout uses Git for indexed paths. An
/// ordinary directory or untracked entry uses the filesystem.
///
/// # Errors
/// A stale, occupied or invalid path, checkout refusal, or failed move.
pub async fn rename(
    context: RenameGit<'_>,
    root: &Root,
    from: &RelPath,
    to: &RelPath,
) -> Result<(), FileError> {
    let (git, required) = match context {
        RenameGit::Plain => return move_on_disk(root, from, to).await,
        RenameGit::Detect(git) => (git, false),
        RenameGit::Registered(git) => (git, true),
    };
    let Some(entries) = prepare_move(root, from, to).await? else {
        return Ok(());
    };
    let git_dir = {
        let (root, from) = (root.clone(), from.clone());
        blocking(move || {
            if !required
                && fs::symlink_metadata(root.path().join(".git"))
                    .is_err_and(|error| error.kind() == ErrorKind::NotFound)
            {
                return Ok(None);
            }
            checkout_dir(&root, &from).map(Some)
        })
        .await?
    };
    let Some(git_dir) = git_dir else {
        return move_on_disk(root, from, to).await;
    };
    verify_top(git, root, from).await?;
    let source = relative(root, &entries.0.path, from)?;
    let target = relative(root, &entries.1.path, to)?;
    let command = || git.command(root.path()).checkout_index();
    let output = command()
        .args(["ls-files", "--stage", "-z", "--", &source, &target])
        .output()
        .await?
        .checked()?;
    let tracked = check_index(&output.stdout, &source, &target, from, to)?;

    let (root_copy, old, new) = (root.clone(), from.clone(), to.clone());
    blocking(move || {
        if checkout_dir(&root_copy, &old)? != git_dir
            || check_paths(&root_copy, &old, &new)?.as_ref() != Some(&entries)
        {
            return Err(FileError::Changed(old));
        }
        if !tracked {
            move_entries(&entries)?;
        }
        Ok(())
    })
    .await?;
    if tracked {
        // A failed Git move must stay a failure. Falling back here would
        // discard its conflict/lock result and leave an unstaged move.
        command().args(["mv", "--", &source, &target]).run().await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;

async fn move_on_disk(root: &Root, from: &RelPath, to: &RelPath) -> Result<(), FileError> {
    let (root, from, to) = (root.clone(), from.clone(), to.clone());
    blocking(move || {
        if let Some(entries) = check_paths(&root, &from, &to)? {
            move_entries(&entries)?;
        }
        Ok(())
    })
    .await
}

async fn prepare_move(
    root: &Root,
    from: &RelPath,
    to: &RelPath,
) -> Result<Option<(Target, Target)>, FileError> {
    let (root, from, to) = (root.clone(), from.clone(), to.clone());
    blocking(move || check_paths(&root, &from, &to)).await
}

fn check_paths(
    root: &Root,
    from: &RelPath,
    to: &RelPath,
) -> Result<Option<(Target, Target)>, FileError> {
    let source = root.entry(from)?;
    if !source.exists {
        return Err(PathError::NotFound(from.clone()).into());
    }
    if from == to {
        return Ok(None);
    }
    let target = root.entry(to)?;
    if target.exists && !case_alias(&source.path, &target.path).map_err(FileError::Io)? {
        return Err(FileError::Exists(to.clone()));
    }
    if target.path.starts_with(&source.path) {
        return Err(FileError::Kind(to.clone(), "place outside what is moved"));
    }
    Ok(Some((source, target)))
}

fn move_entries((source, target): &(Target, Target)) -> Result<(), FileError> {
    fs::rename(&source.path, &target.path).map_err(FileError::Io)
}

fn case_alias(source: &Path, target: &Path) -> io::Result<bool> {
    let (Some(parent), Some(old), Some(new)) =
        (source.parent(), source.file_name(), target.file_name())
    else {
        return Ok(false);
    };
    let case_only = match (old.to_str(), new.to_str()) {
        (Some(old), Some(new)) => old != new && old.to_lowercase() == new.to_lowercase(),
        _ => false,
    };
    if !case_only || Some(parent) != target.parent() {
        return Ok(false);
    }
    // The destination resolved because the host folds case. Confirm the
    // source is the actual directory entry and no separate destination
    // has that spelling (including a hard link on a case-sensitive host).
    let mut original = false;
    for entry in fs::read_dir(parent)? {
        let name = entry?.file_name();
        if name == new {
            return Ok(false);
        }
        original |= name == old;
    }
    Ok(original)
}

fn checkout_dir(root: &Root, from: &RelPath) -> Result<PathBuf, FileError> {
    let invalid = || FileError::Changed(from.clone());
    let git_dir = gitfile::checkout_git_dir(root.path()).ok_or_else(invalid)?;
    match fs::symlink_metadata(git_dir.join("index")) {
        Ok(index) if index.is_file() => {}
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Ok(_) => return Err(invalid()),
        Err(error) => return Err(FileError::Io(error)),
    }
    Ok(git_dir)
}

async fn verify_top(git: &Git, root: &Root, from: &RelPath) -> Result<(), FileError> {
    let output = git
        .command(root.path())
        .checkout_index()
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .await?
        .checked()?;
    let path =
        PathBuf::from(String::from_utf8_lossy(&output.stdout).trim_end_matches(['\r', '\n']));
    let top = blocking(move || fs::canonicalize(path).map_err(FileError::Io)).await?;
    if top != root.path() {
        return Err(FileError::Changed(from.clone()));
    }
    Ok(())
}

fn relative(root: &Root, path: &Path, input: &RelPath) -> Result<String, FileError> {
    let relative = path
        .strip_prefix(root.path())
        .map_err(|_outside| PathError::Outside(input.clone()))?;
    let parts = relative.iter().map(|name| {
        name.to_str()
            .ok_or_else(|| PathError::Platform(input.clone()))
    });
    Ok(parts.collect::<Result<Vec<_>, _>>()?.join("/"))
}

fn check_index(
    output: &[u8],
    source: &str,
    target: &str,
    from: &RelPath,
    to: &RelPath,
) -> Result<bool, FileError> {
    let contains = |entry: &[u8], name: &str| {
        entry
            .strip_prefix(name.as_bytes())
            .is_some_and(|suffix| suffix.is_empty() || suffix.starts_with(b"/"))
    };
    let bad_index = || GitError::Unexpected {
        what: "file rename's index entries",
    };
    let mut tracked = false;
    for record in output
        .split(|byte| *byte == 0)
        .filter(|record| !record.is_empty())
    {
        let mut fields = record.splitn(2, |byte| *byte == b'\t');
        let mode = fields.next().ok_or_else(bad_index)?;
        let entry = fields.next().ok_or_else(bad_index)?;
        if contains(entry, target) {
            return Err(FileError::Exists(to.clone()));
        }
        if !contains(entry, source) {
            return Err(bad_index().into());
        }
        if mode.starts_with(b"160000 ") || !mode.ends_with(b" 0") {
            // A gitlink move can also edit .gitmodules. An unmerged entry
            // carries multiple stages, which a rename must not resolve.
            return Err(FileError::Changed(from.clone()));
        }
        tracked = true;
    }
    Ok(tracked)
}
