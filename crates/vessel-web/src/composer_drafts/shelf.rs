//! One private, versioned draft checkpoint shared by local UI launches.
//! A process lock covers the read/change/publish sequence and byte collection.

use std::collections::HashSet;
use std::fmt::Write as _;
use std::fs::{self, File as FsFile, OpenOptions};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use chrono::{DateTime, TimeDelta, Utc};

use super::model::{Document, Entry, Head, Input, Key, Lifecycle, Moved, Snapshot, Version};
use crate::keep::disk;
use crate::wire::DraftText;

const CATALOGUE: &str = "records.json";
const MAX_DOCUMENT: u64 = 4 * 1024 * 1024;
const MAX_RECORDS: usize = 512;
const MAX_FILES: usize = 512;
const MAX_BLOB_BYTES: u64 = 512 * 1024 * 1024;
pub(super) const MAX_FILE: usize = 50 * 1024 * 1024;
const FINALIZED: TimeDelta = TimeDelta::minutes(5);
const STAGING: Duration = Duration::from_secs(5 * 60);

#[derive(Debug, thiserror::Error)]
pub(super) enum ShelfError {
    #[error("The draft changed in another editor.")]
    Conflict,
    #[error("The draft or the attachment was not found.")]
    Missing,
    #[error("This draft exceeds the supported storage limits.")]
    Limit,
    #[error("The saved draft cannot be read or kept on this device.")]
    Storage,
}

pub(super) struct Shelf {
    root: PathBuf,
    document: Document,
    _lock: FsFile,
}

impl Shelf {
    pub(super) fn open(root: &Path, now: DateTime<Utc>) -> Result<Self, ShelfError> {
        disk::ensure_directory(root).map_err(|_error| ShelfError::Storage)?;
        let lock = lock_at(root)?;
        let document = match disk::read(&root.join(CATALOGUE), MAX_DOCUMENT)
            .map_err(|_error| ShelfError::Storage)?
        {
            Some(bytes) => {
                serde_json::from_slice::<Document>(&bytes).map_err(|_error| ShelfError::Storage)?
            }
            None => Document::default(),
        };
        if document.version != 2 {
            return Err(ShelfError::Storage);
        }
        let mut shelf = Self {
            root: root.to_owned(),
            document,
            _lock: lock,
        };
        let before = shelf.document.entries.len();
        let heads = &mut shelf.document.heads;
        shelf.document.entries.retain(|entry| {
            let keep = entry.lifecycle == Lifecycle::Active
                || now.signed_duration_since(entry.at) < FINALIZED;
            if !keep {
                heads.push(Head {
                    key: entry.key.clone(),
                    revision: entry.revision,
                });
            }
            keep
        });
        if before != shelf.document.entries.len() {
            shelf.checkpoint()?;
        }
        let _usage = shelf.collect(SystemTime::now())?;
        Ok(shelf)
    }

    pub(super) fn read(
        &mut self,
        key: &Key,
        legacy: Option<DraftText>,
        now: DateTime<Utc>,
    ) -> Result<Snapshot, ShelfError> {
        if self.revision_for(key) == 0
            && let Some(prior) = key.legacy()
            && !self.document.imported.contains(&prior)
            && let Some(text) = legacy.filter(|text| !text.is_empty())
        {
            self.document.imported.push(prior);
            self.replace(
                key.clone(),
                Lifecycle::Active,
                Some(Input {
                    text,
                    files: Vec::new(),
                    context: Vec::new(),
                }),
                now,
            )?;
            self.checkpoint()?;
        }
        Ok(self.snapshot(key))
    }

    pub(super) fn write(
        &mut self,
        key: &Key,
        base: &Version,
        lifecycle: Lifecycle,
        input: Option<Input>,
        now: DateTime<Utc>,
    ) -> Result<Snapshot, ShelfError> {
        let entry = self.entry(key);
        if entry.is_some() != base.present
            || entry.map(|entry| entry.id.as_str()) != base.id.as_deref()
            || self.revision_for(key) != base.revision
        {
            return Err(ShelfError::Conflict);
        }
        if let Some(input) = &input {
            self.check_files(key, input)?;
        }
        let lifecycle = if lifecycle == Lifecycle::Active && input.as_ref().is_none_or(Input::empty)
        {
            Lifecycle::Abandoned
        } else {
            lifecycle
        };
        self.replace(key.clone(), lifecycle, input, now)?;
        self.checkpoint()?;
        Ok(self.snapshot(key))
    }

    pub(super) fn move_to(
        &mut self,
        key: &Key,
        base: &Version,
        to: &Key,
        now: DateTime<Utc>,
    ) -> Result<Moved, ShelfError> {
        let Key::Session { node, .. } = to else {
            return Err(ShelfError::Conflict);
        };
        match key {
            Key::Session { .. } => return Err(ShelfError::Conflict),
            Key::Workspace { node: source, .. } if source != node => {
                return Err(ShelfError::Conflict);
            }
            Key::New | Key::Workspace { .. } => {}
        }
        if self
            .entry(to)
            .and_then(|entry| entry.input.as_ref())
            .is_some()
        {
            return Err(ShelfError::Conflict);
        }
        let source = self.entry(key).ok_or(ShelfError::Conflict)?;
        if !base.present
            || source.revision != base.revision
            || Some(source.id.as_str()) != base.id.as_deref()
        {
            return Err(ShelfError::Conflict);
        }
        let input = source.input.clone().ok_or(ShelfError::Conflict)?;
        self.replace(key.clone(), Lifecycle::Abandoned, None, now)?;
        self.replace(to.clone(), Lifecycle::Active, Some(input), now)?;
        self.checkpoint()?;
        Ok(Moved {
            source: self.snapshot(key),
            destination: self.snapshot(to),
        })
    }

    fn replace(
        &mut self,
        key: Key,
        lifecycle: Lifecycle,
        input: Option<Input>,
        now: DateTime<Utc>,
    ) -> Result<(), ShelfError> {
        let found = self
            .document
            .entries
            .iter()
            .position(|entry| entry.key == key);
        if found.is_none() && self.document.entries.len() >= MAX_RECORDS {
            return Err(ShelfError::Limit);
        }
        let revision = self.advance()?;
        let id = match found.and_then(|idx| self.document.entries.get(idx)) {
            Some(previous) if previous.lifecycle == Lifecycle::Active => previous.id.clone(),
            _ => fresh_id()?,
        };
        let entry = Entry {
            key,
            id,
            revision,
            at: now,
            lifecycle,
            input: if lifecycle == Lifecycle::Active {
                input
            } else {
                None
            },
        };
        self.document.heads.retain(|head| head.key != entry.key);
        match found {
            Some(idx) => {
                *self
                    .document
                    .entries
                    .get_mut(idx)
                    .ok_or(ShelfError::Storage)? = entry;
            }
            None => self.document.entries.push(entry),
        }
        Ok(())
    }

    fn advance(&mut self) -> Result<u64, ShelfError> {
        self.document.revision = self
            .document
            .revision
            .checked_add(1)
            .ok_or(ShelfError::Limit)?;
        Ok(self.document.revision)
    }

    fn checkpoint(&self) -> Result<(), ShelfError> {
        let bytes = serde_json::to_vec(&self.document).map_err(|_error| ShelfError::Storage)?;
        if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_DOCUMENT {
            return Err(ShelfError::Limit);
        }
        disk::write(&self.root.join(CATALOGUE), &bytes).map_err(|_error| ShelfError::Storage)
    }

    fn entry(&self, key: &Key) -> Option<&Entry> {
        self.document.entries.iter().find(|entry| &entry.key == key)
    }

    fn revision_for(&self, key: &Key) -> u64 {
        self.entry(key).map_or_else(
            || {
                self.document
                    .heads
                    .iter()
                    .find(|head| &head.key == key)
                    .map_or(0, |head| head.revision)
            },
            |entry| entry.revision,
        )
    }

    fn snapshot(&self, key: &Key) -> Snapshot {
        let entry = self.entry(key).cloned();
        Snapshot {
            revision: self.revision_for(key),
            entry,
        }
    }

    fn check_files(&self, key: &Key, input: &Input) -> Result<(), ShelfError> {
        let mut ids = HashSet::new();
        if input.files.len() > MAX_FILES || input.context.len() > MAX_FILES {
            return Err(ShelfError::Limit);
        }
        for file in &input.files {
            if self.document.entries.iter().any(|entry| {
                &entry.key != key
                    && entry
                        .input
                        .as_ref()
                        .is_some_and(|held| held.files.iter().any(|owned| owned.id == file.id))
            }) {
                return Err(ShelfError::Conflict);
            }
            if !ids.insert(&file.id)
                || file.name.is_empty()
                || file.name.len() > 255
                || file.mime.len() > 127
                || size(&self.blob(&file.id)?)? != file.size
            {
                return Err(ShelfError::Limit);
            }
        }
        Ok(())
    }

    pub(super) fn stage(&self, bytes: &[u8], now: SystemTime) -> Result<String, ShelfError> {
        if bytes.len() > MAX_FILE {
            return Err(ShelfError::Limit);
        }
        let (count, total) = self.collect(now)?;
        if count >= MAX_FILES
            || total.saturating_add(u64::try_from(bytes.len()).unwrap_or(u64::MAX)) > MAX_BLOB_BYTES
        {
            return Err(ShelfError::Limit);
        }
        let id = fresh_id()?;
        disk::write(&self.blob(&id)?, bytes).map_err(|_error| ShelfError::Storage)?;
        Ok(id)
    }

    pub(super) fn file(&self, key: &Key, id: &str) -> Result<Vec<u8>, ShelfError> {
        let held = self
            .entry(key)
            .and_then(|entry| entry.input.as_ref())
            .and_then(|input| input.files.iter().find(|file| file.id == id))
            .ok_or(ShelfError::Missing)?;
        let path = self.blob(id)?;
        if size(&path)? != held.size {
            return Err(ShelfError::Missing);
        }
        let bytes = disk::read(&path, held.size)
            .map_err(|_error| ShelfError::Missing)?
            .ok_or(ShelfError::Missing)?;
        if u64::try_from(bytes.len()).ok() == Some(held.size) {
            Ok(bytes)
        } else {
            Err(ShelfError::Missing)
        }
    }

    pub(super) fn collect(&self, now: SystemTime) -> Result<(usize, u64), ShelfError> {
        let held: HashSet<_> = self
            .document
            .entries
            .iter()
            .filter_map(|entry| entry.input.as_ref())
            .flat_map(|input| input.files.iter().map(|file| file.id.as_str()))
            .collect();
        let mut count = 0_usize;
        let mut total = 0_u64;
        for entry in fs::read_dir(&self.root).map_err(|_error| ShelfError::Storage)? {
            let entry = entry.map_err(|_error| ShelfError::Storage)?;
            let name = entry.file_name();
            let Some((id, "")) = name.to_str().and_then(|name| name.rsplit_once(".blob")) else {
                continue;
            };
            if !valid_id(id) {
                continue;
            }
            let metadata =
                fs::symlink_metadata(entry.path()).map_err(|_error| ShelfError::Storage)?;
            if !metadata.is_file() {
                continue;
            }
            let old = metadata
                .modified()
                .ok()
                .and_then(|then| now.duration_since(then).ok())
                .is_some_and(|age| age >= STAGING);
            if old && !held.contains(id) {
                fs::remove_file(entry.path()).map_err(|_error| ShelfError::Storage)?;
            } else {
                count = count.saturating_add(1);
                total = total.saturating_add(metadata.len());
            }
        }
        Ok((count, total))
    }

    fn blob(&self, id: &str) -> Result<PathBuf, ShelfError> {
        if !valid_id(id) {
            return Err(ShelfError::Missing);
        }
        Ok(self.root.join(format!("{id}.blob")))
    }
}

fn lock_at(root: &Path) -> Result<FsFile, ShelfError> {
    let path = root.join("transaction.lock");
    let mut options = OpenOptions::new();
    let _options = options.read(true).write(true).create(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        let _mode = options.mode(0o600);
    }
    let file = options.open(path).map_err(|_error| ShelfError::Storage)?;
    file.lock().map_err(|_error| ShelfError::Storage)?;
    Ok(file)
}

fn size(path: &Path) -> Result<u64, ShelfError> {
    let metadata = fs::symlink_metadata(path).map_err(|_error| ShelfError::Missing)?;
    if metadata.is_file() {
        Ok(metadata.len())
    } else {
        Err(ShelfError::Missing)
    }
}

fn valid_id(id: &str) -> bool {
    id.len() == 32
        && id
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn fresh_id() -> Result<String, ShelfError> {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).map_err(|_error| ShelfError::Storage)?;
    let mut id = String::with_capacity(32);
    for byte in bytes {
        write!(id, "{byte:02x}").map_err(|_: std::fmt::Error| ShelfError::Storage)?;
    }
    Ok(id)
}

#[cfg(test)]
mod tests;
