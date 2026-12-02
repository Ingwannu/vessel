//! Project restart evidence onto ordinary drafts without turning unknown
//! delivery into another submit. The journal owns captured input separately.

use super::{KeptFile, LocalFailure, Manifest, Store};
use crate::areas::Areas;
use std::{collections::HashMap, sync::Arc};
use vessel_app_link::attachments::local::{KeptPrompt, PendingPrompt};
use vessel_app_view::composer::{drafts::DraftKey, local::LocalFile, tray::Origin};
use vessel_proto::{NodeId, SessionId};

pub(super) type Recovered = HashMap<(NodeId, SessionId), PendingPrompt>;

#[derive(Debug)]
pub(super) struct Restore {
    manifest: Manifest,
    files: Vec<(DraftKey, bool, Arc<LocalFile>)>,
    prompts: Vec<KeptPrompt>,
}

impl Restore {
    pub(super) fn read(
        store: &Store,
        drafts: &vessel_app_view::composer::drafts::Drafts,
    ) -> Result<Self, LocalFailure> {
        let manifest = store.load_manifest()?;
        let prompts = store.pending_prompts()?;
        let ordinary = manifest
            .files()
            .iter()
            .filter(|entry| {
                !drafts.is_abandoned(entry.draft) && !prompts.iter().any(|kept| owns(kept, entry))
            })
            .cloned()
            .map(|mut entry| {
                // A workspace source stays visible. Its journal already owns
                // uncertainty, so the pre-send pill lock must not survive it.
                if prompts
                    .iter()
                    .any(|kept| kept.prompt.draft_key() == entry.draft)
                {
                    entry.unconfirmed = false;
                }
                entry
            })
            .collect();
        let manifest = Manifest::new(ordinary)?;
        let files = manifest
            .files()
            .iter()
            .map(|kept| {
                store
                    .get(&kept.record)
                    .map(|file| (kept.draft, kept.unconfirmed, file))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            manifest,
            files,
            prompts,
        })
    }

    pub(super) fn apply(self, areas: &mut Areas) -> Manifest {
        let local = &mut areas.composer.local;
        for (draft, unconfirmed, file) in self.files {
            let tray = areas.composer.trays.tray(draft);
            let _key = tray.add(
                file.record.name.as_str(),
                file.record.size.value(),
                Origin::Stored(Arc::clone(&file)),
            );
            if unconfirmed {
                let _new = local.recovered.insert(draft);
            }
        }
        for kept in self.prompts {
            let prompt = kept.prompt;
            if prompt.workspace.is_some() {
                let owner = (prompt.node, prompt.session);
                if kept.accepted.is_some() {
                    if areas.composer.drafts.is_abandoned(prompt.draft_key()) {
                        continue;
                    }
                    let _new = local.workspace_accepted.insert(owner);
                }
                let _previous = local.prompts.insert(owner, prompt);
                continue;
            }
            let key = DraftKey::Session {
                session: prompt.session,
            };
            if let Some(at) = prompt.draft_at {
                areas.composer.drafts.settle(key, &prompt.text, at);
            }
            if kept.accepted.is_none() {
                let _previous = local.prompts.insert((prompt.node, prompt.session), prompt);
            }
        }
        self.manifest
    }
}

fn owns(held: &KeptPrompt, file: &KeptFile) -> bool {
    file.draft
        == DraftKey::Session {
            session: held.prompt.session,
        }
        && held
            .prompt
            .files
            .iter()
            .any(|record| record.key == file.record.key)
}

#[cfg(test)]
mod tests;
