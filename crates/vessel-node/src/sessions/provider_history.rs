//! Recover only the provider text beyond this ended session's durable log.
//! The original node's session claim excludes a concurrent interactive resume.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use tokio::sync::Semaphore;
use vessel_harness::{Profile, SavedMessage, saved_messages, supports_saved_messages};
use vessel_proto::{
    AgentEvent, ContentBlock, EventRecord, EventSeq, HarnessKind, HarnessRef, HarnessSessionId,
    SessionEvent, SessionId,
};

use super::{Found, Sessions};
use crate::error::ServiceError;
use crate::profiles::NodeProfiles;

mod prefix;

static READERS: Semaphore = Semaphore::const_new(4);

pub(crate) async fn canonical_home(home: &Path) -> Option<(PathBuf, String)> {
    let canonical = tokio::fs::canonicalize(home).await.ok()?;
    let metadata = tokio::fs::metadata(&canonical).await.ok()?;
    if !metadata.is_dir() {
        return None;
    }
    let path = canonical.to_str()?;
    #[cfg(unix)]
    let binding = {
        use std::os::unix::fs::MetadataExt as _;

        // A new home installed at the same path is still another store.
        format!("{}:{}:{path}", metadata.dev(), metadata.ino())
    };
    #[cfg(not(unix))]
    let binding = {
        let created = metadata
            .created()
            .ok()?
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?;
        format!("{}:{path}", created.as_nanos())
    };
    Some((canonical, binding))
}

impl Sessions {
    pub(crate) async fn restore_saved_history(
        &self,
        id: SessionId,
        profiles: &NodeProfiles,
        scratch: &Path,
    ) -> Result<(), ServiceError> {
        let Found::Stored(info) = self.find(id).await? else {
            return Ok(());
        };
        let Some(cwd) = info.spec.cwd.as_ref() else {
            return Ok(());
        };
        if !supports_saved_messages(&info.spec.harness)
            || info.profile != info.spec.profile
            || self.visible(id)
        {
            return Ok(());
        }
        let unavailable = match tokio::fs::metadata(cwd).await {
            Ok(metadata) => !metadata.is_dir(),
            Err(error) => matches!(
                error.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
            ),
        };
        if !unavailable {
            return Ok(());
        }
        let Some(native) = info.harness_session.as_ref() else {
            return Ok(());
        };
        let Some(home_at_launch) = self.store.provider_history_home(id).await? else {
            return Ok(());
        };
        let profile = match &info.profile {
            Some(name) => profiles.get(name),
            None => Profile::default_of(&info.spec.harness).ok(),
        };
        let Some(profile) = profile.filter(|profile| profile.harness() == info.spec.harness) else {
            return Ok(());
        };
        let Some(home) = profiles.env().saved_history_home(&profile) else {
            return Ok(());
        };
        let Some((root, _binding)) = canonical_home(&home)
            .await
            .filter(|(_root, binding)| binding == &home_at_launch)
        else {
            return Ok(());
        };
        // Recheck the durable snapshot under the start claim. The file
        // reader has its own permit even if this RPC is cancelled.
        let Ok(claim) = self.claim(id) else {
            return Ok(());
        };
        let Found::Stored(current) = self.find(id).await? else {
            return Ok(());
        };
        if info.next_seq != current.next_seq
            || info.harness_session != current.harness_session
            || info.profile != current.profile
            || info.spec != current.spec
            || self.visible(id)
        {
            return Ok(());
        }
        let Some(history) = self
            .provider_text(&info.spec.harness, &root, scratch, cwd, native)
            .await?
        else {
            return Ok(());
        };
        if canonical_home(&home)
            .await
            .is_none_or(|(_root, binding)| binding != home_at_launch)
        {
            return Ok(());
        }
        if let Some(missing) = self
            .missing_provider_messages(id, current.next_seq, history)
            .await?
            && let Some(records) = records(current.next_seq, missing)
            && !records.is_empty()
        {
            let store = self.store.clone();
            // Once queued, carry the claim through the writer's answer even
            // when the viewer disconnects. Resume cannot take a stale cursor.
            self.tasks
                .spawn(async move {
                    let _claim = claim;
                    store.append(id, records).await
                })
                .await
                .map_err(ServiceError::Task)??;
        }
        Ok(())
    }

    async fn provider_text(
        &self,
        harness: &HarnessRef,
        root: &Path,
        scratch: &Path,
        cwd: &Path,
        native: &HarnessSessionId,
    ) -> Result<Option<Vec<SavedMessage>>, ServiceError> {
        let Ok(permit) = READERS.try_acquire() else {
            return Ok(None);
        };
        let file_harness = harness.clone();
        let (file_root, file_cwd, file_id) = (root.to_owned(), cwd.to_owned(), native.clone());
        let read = tokio::task::spawn_blocking(move || {
            (
                saved_messages(&file_harness, &file_root, &file_cwd, &file_id),
                permit,
            )
        });
        let (file, _permit) = read.await.map_err(ServiceError::Task)?;
        if file.is_some() || *harness != HarnessRef::Known(HarnessKind::Codex) {
            return Ok(file);
        }
        Ok(self
            .runtime
            .read_codex_history(root, scratch, cwd, native)
            .await)
    }

    async fn missing_provider_messages(
        &self,
        id: SessionId,
        until: EventSeq,
        history: Vec<SavedMessage>,
    ) -> Result<Option<Vec<SavedMessage>>, ServiceError> {
        let mut prefix = prefix::Prefix::default();
        let mut from = EventSeq::ZERO;
        while from < until {
            let page = self.store.read_events(id, from, 1000).await?;
            if page.records.first().is_none_or(|record| record.seq != from)
                || page.next <= from
                || page.next > until
            {
                return Ok(None);
            }
            for record in &page.records {
                if !prefix.observe(&record.event) {
                    return Ok(None);
                }
            }
            from = page.next;
        }
        Ok(prefix.missing(history))
    }
}

fn records(from: EventSeq, history: Vec<SavedMessage>) -> Option<Vec<Arc<EventRecord>>> {
    use vessel_harness::SavedRole;

    let at = chrono::Utc::now();
    let mut seq = from;
    let mut records = Vec::with_capacity(history.len());
    for message in history {
        let content = ContentBlock::Text { text: message.text };
        let event = match message.role {
            SavedRole::Assistant => AgentEvent::MessageChunk { content },
            SavedRole::User => AgentEvent::UserMessageChunk { content },
        };
        records.push(Arc::new(EventRecord {
            seq,
            at,
            event: SessionEvent::Agent { event },
        }));
        seq = seq.next()?;
    }
    Some(records)
}
