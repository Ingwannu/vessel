//! Durable evidence for one prompt before it crosses an admitted transport.
//! Acceptance requires the successful original reply or its exact keyed receipt.

use super::{EntryKind, LocalFailure, Store, create, private_entry};
use crate::attachments::receipts::WorkspacePromptSource;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs::{File, OpenOptions},
    io::{Read as _, Write as _},
    path::Path,
};
use vessel_app_view::composer::{
    drafts::{DraftKey, Drafts},
    local::LocalRecord,
};
use vessel_proto::{
    ContentBlock, Delivered, Delivery, NodeId, SessionId, timeline::ClientMessageId,
};

const FILE: &str = "pending-prompts.json";
const MAX_BYTES: u64 = 16 * 1024 * 1024;
const MAX_RECORDS: usize = 128;

/// A device-local snapshot of the final payload and its original owner.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PendingPrompt {
    /// The canonical node identity.
    pub node: NodeId,
    /// The session addressed by the original call.
    pub session: SessionId,
    /// The immutable local submission identifier.
    pub message: ClientMessageId,
    /// Original editor text, shown separately on uncertain restart.
    pub text: String,
    /// The captured ordinary editor revision, when it was saved.
    pub draft_at: Option<DateTime<Utc>>,
    /// Optional original workspace tab. Old session-only checkpoints omit it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace: Option<WorkspacePromptSource>,
    /// The exact content sent to the node after negotiated conversion.
    pub content: Vec<ContentBlock>,
    /// The local byte records retained for restart.
    pub files: Vec<LocalRecord>,
    /// The requested delivery behaviour.
    pub delivery: Delivery,
    /// Older checkpoints used an unkeyed prompt and cannot be observed.
    #[serde(default)]
    pub identified: bool,
}

impl PendingPrompt {
    fn valid(&self) -> bool {
        use vessel_app_view::{layout::LayoutKey, machine_book::Name};

        (!self.identified || self.delivery == Delivery::Start)
            && self.workspace.as_ref().is_none_or(|source| {
                self.delivery == Delivery::Start
                    && source.target.node == self.node
                    && Name::parse(source.machine.as_str()).is_ok()
                    && match &source.layout {
                        LayoutKey::Workspace { .. } => {
                            source.layout == source.target.workspace_key()
                        }
                        LayoutKey::Session { machine, .. } => *machine == source.machine,
                    }
            })
    }
    /// The editor that produced the input, independent of the created session.
    #[must_use]
    pub fn draft_key(&self) -> DraftKey {
        self.workspace.as_ref().map_or(
            DraftKey::Session {
                session: self.session,
            },
            |source| source.target.into(),
        )
    }

    /// Exact typed original only when its initial transport was identified.
    #[must_use]
    pub fn lookup(&self) -> Option<vessel_proto::timeline::ObservePromptReceipt> {
        (self.identified && self.delivery == Delivery::Start).then(|| {
            vessel_proto::timeline::ObservePromptReceipt {
                request: vessel_proto::timeline::SubmitPrompt {
                    session: self.session,
                    message: self.message.clone(),
                    content: self.content.clone(),
                    delivery: vessel_proto::timeline::SubmissionDelivery::Start,
                    native_command: None,
                },
            }
        })
    }
}

impl std::fmt::Debug for PendingPrompt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PendingPrompt")
            .field("node", &self.node)
            .field("session", &self.session)
            .field("message", &self.message)
            .finish_non_exhaustive()
    }
}

/// No outcome means the process lacks proof, including if it crashed just
/// before dispatch. This state is never permission to retry.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeptPrompt {
    /// The original input and destination.
    pub prompt: PendingPrompt,
    /// Authoritative result correlated by the original connection, if known.
    pub accepted: Option<Delivered>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Journal {
    entries: Vec<KeptPrompt>,
}

impl Store {
    /// Read the journal without changing its state.
    ///
    /// # Errors
    /// Returns an error for invalid or unreadable pending state.
    pub fn pending_prompts(&self) -> Result<Vec<KeptPrompt>, LocalFailure> {
        self.with_journal(|root| Ok(read(root)?.entries))
    }

    /// Commit the complete original payload before dispatch.
    ///
    /// # Errors
    /// Refuses a second pending prompt in this session, insufficient space,
    /// and storage or validation failures.
    pub fn begin_prompt(&self, prompt: PendingPrompt) -> Result<(), LocalFailure> {
        if !prompt.valid() {
            return Err(LocalFailure::Manifest);
        }
        self.with_journal(|root| {
            let mut saved = read(root)?;
            if saved.entries.len() >= MAX_RECORDS
                || saved.entries.iter().any(|entry| {
                    entry.prompt.message == prompt.message
                        || (entry.accepted.is_none()
                            && entry.prompt.node == prompt.node
                            && (entry.prompt.session == prompt.session
                                || (prompt.workspace.is_some()
                                    && entry.prompt.draft_key() == prompt.draft_key())))
                })
            {
                return Err(LocalFailure::Capacity);
            }
            saved.entries.push(KeptPrompt {
                prompt,
                accepted: None,
            });
            write(root, &saved)
        })
    }

    /// Commit that request's actual reply. Equal text or a different request
    /// for the same session is insufficient proof of acceptance.
    ///
    /// # Errors
    /// Refuses an unmatched request or unusable storage.
    pub(crate) fn accept_prompt(
        &self,
        prompt: &PendingPrompt,
        delivered: Delivered,
    ) -> Result<(), LocalFailure> {
        self.with_journal(|root| {
            let mut saved = read(root)?;
            let entry = saved
                .entries
                .iter_mut()
                .find(|entry| entry.prompt == *prompt && entry.accepted.is_none())
                .ok_or(LocalFailure::Manifest)?;
            entry.accepted = Some(delivered);
            write(root, &saved)
        })
    }

    /// Persist acceptance of the exact request under its original destination.
    pub(crate) fn accept_observed(
        &self,
        node: NodeId,
        request: &vessel_proto::timeline::ObservePromptReceipt,
        delivered: Delivered,
    ) -> Result<(), LocalFailure> {
        self.with_journal(|root| {
            let mut saved = read(root)?;
            let entry = saved
                .entries
                .iter_mut()
                .find(|entry| {
                    let prompt = &entry.prompt;
                    prompt.node == node
                        && prompt.session == request.request.session
                        && prompt.message == request.request.message
                        && prompt.lookup().as_ref() == Some(request)
                })
                .ok_or(LocalFailure::Manifest)?;
            match entry.accepted {
                Some(prior) if prior == delivered => Ok(()),
                Some(_) => Err(LocalFailure::Manifest),
                None => {
                    entry.accepted = Some(delivered);
                    write(root, &saved)
                }
            }
        })
    }

    /// Compact acknowledged records only after the ordinary draft write
    /// and attachment manifest both prove the old snapshot is superseded.
    pub(crate) fn compact_prompts(&self, drafts: &Drafts) -> Result<(), LocalFailure> {
        self.with_journal(|root| {
            let mut saved = read(root)?;
            if saved.entries.is_empty() {
                return Ok(());
            }
            let manifest = super::manifest::read(root)?;
            let before = saved.entries.len();
            saved.entries.retain(|entry| {
                let prompt = &entry.prompt;
                let key = prompt.draft_key();
                let has_text = prompt
                    .draft_at
                    .is_some_and(|stamp| drafts.capture(key, &prompt.text) == Some(stamp));
                entry.accepted.is_none()
                    || has_text
                    || manifest.files().iter().any(|held| {
                        (held.draft == key
                            || held.draft
                                == (DraftKey::Session {
                                    session: prompt.session,
                                }))
                            && prompt.files.iter().any(|file| file.key == held.record.key)
                    })
            });
            if saved.entries.len() == before {
                return Ok(());
            }
            write(root, &saved)
        })
    }

    fn with_journal<T>(
        &self,
        operation: impl FnOnce(&Path) -> Result<T, LocalFailure>,
    ) -> Result<T, LocalFailure> {
        let inner = self.0.lock().map_err(|_poisoned| LocalFailure::Barrier)?;
        private_entry(&inner.root, EntryKind::Directory)?;
        let lock_path = inner.root.join("pending-prompts.lock");
        let mut options = OpenOptions::new();
        let _options = options.read(true).write(true).create(true).truncate(false);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt as _;
            let _mode = options.mode(0o600);
        }
        let lock = options.open(&lock_path)?;
        private_entry(&lock_path, EntryKind::File)?;
        lock.lock()?;
        operation(&inner.root)
    }
}

fn read(root: &Path) -> Result<Journal, LocalFailure> {
    let path = root.join(FILE);
    if !path.try_exists()? {
        return Ok(Journal::default());
    }
    private_entry(&path, EntryKind::File)?;
    let file = File::open(path)?;
    let mut bytes = Vec::new();
    let _count = file
        .take(MAX_BYTES.saturating_add(1))
        .read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_BYTES {
        return Err(LocalFailure::Manifest);
    }
    let journal: Journal =
        serde_json::from_slice(&bytes).map_err(|_error| LocalFailure::Manifest)?;
    let mut messages = HashSet::new();
    let mut pending = HashSet::new();
    let mut workspace = HashSet::new();
    if journal.entries.len() > MAX_RECORDS
        || !journal.entries.iter().all(|entry| {
            messages.insert(entry.prompt.message.clone())
                && entry.prompt.valid()
                && (entry.accepted.is_some()
                    || (pending.insert((entry.prompt.node, entry.prompt.session))
                        && (entry.prompt.workspace.is_none()
                            || workspace.insert(entry.prompt.draft_key()))))
        })
    {
        return Err(LocalFailure::Manifest);
    }
    Ok(journal)
}

fn write(root: &Path, journal: &Journal) -> Result<(), LocalFailure> {
    let bytes = serde_json::to_vec(journal).map_err(|_error| LocalFailure::Manifest)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_BYTES {
        return Err(LocalFailure::Capacity);
    }
    let (_key, temporary, mut output) = create(root)?;
    let written = output.write_all(&bytes).and_then(|()| output.sync_all());
    drop(output);
    let written = written.and_then(|()| std::fs::rename(&temporary, root.join(FILE)));
    if written.is_err() {
        drop(std::fs::remove_file(temporary));
    }
    written?;
    #[cfg(unix)]
    File::open(root)?.sync_all()?;
    Ok(())
}

pub(super) fn protected(
    root: &Path,
) -> Result<Vec<vessel_app_view::composer::local::LocalKey>, LocalFailure> {
    Ok(read(root)?
        .entries
        .into_iter()
        .filter(|entry| entry.accepted.is_none())
        .flat_map(|entry| entry.prompt.files.into_iter().map(|file| file.key))
        .collect())
}

#[cfg(test)]
mod tests;
