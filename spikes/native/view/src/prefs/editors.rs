//! The editor chosen per project for Open (TRACKER 467, Paseo's
//! `hooks/use-preferred-editor.ts`, pinned 0.18.1).
//!
//! [Decision Log]
//! - Purpose: the header's Open uses the editor last chosen for the
//!   project, as Paseo keeps one per (server, project) on the device.
//! - Choice: the native document keeps Paseo's target id per project
//!   ([`ProjectKey`]: the machine's name and the project's id), written
//!   only once one is chosen (as the folds), and kept tidy with the other
//!   per-project entries ([`ProjectKeyed`]). An id this build does not know
//!   is kept and read as "none listed", so Open falls back to the first
//!   target, as Paseo's `resolvePreferredEditorId` does.
//!   A Forge preference is a provider id. Its URL is checked per opening.
//! - Difference: Paseo also reads an older device-wide choice as a
//!   fallback; Vessel never had one.
//! - Cost: at most [`MAX_PREFERRED_EDITORS`] projects; the oldest choice
//!   goes first.

use serde::{Deserialize, Serialize};
use vessel_proto::ProjectId;

use super::projects::{ProjectKey, ProjectKeyed};
use crate::open_targets::{ForgeSite, Kind, TargetId};

/// The most projects with a chosen editor kept.
pub const MAX_PREFERRED_EDITORS: usize = 256;

/// The workspace header's saved desktop or Forge target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderChoice {
    /// A desktop editor or file manager.
    Desktop(TargetId),
    /// The preferred Forge provider, never a stored URL.
    Forge(ForgeSite),
}

impl HeaderChoice {
    fn from_id(id: &str) -> Option<Self> {
        TargetId::from_id(id)
            .map(Self::Desktop)
            .or_else(|| ForgeSite::from_id(id).map(Self::Forge))
    }

    const fn id(self) -> &'static str {
        match self {
            Self::Desktop(target) => target.id(),
            Self::Forge(site) => site.id(),
        }
    }
}

/// One project's choice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreferredEditor {
    /// The project.
    #[serde(flatten)]
    pub key: ProjectKey,
    /// Paseo's target id.
    pub editor: String,
}

/// The chosen editors, oldest choice first.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PreferredEditors(Vec<PreferredEditor>);

impl PreferredEditors {
    /// Whether none is chosen (the document leaves the field out).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The target chosen for `project` on `machine`, when this build knows
    /// it.
    #[must_use]
    pub fn get(&self, machine: &str, project: ProjectId) -> Option<TargetId> {
        match self.choice(machine, project)? {
            HeaderChoice::Desktop(target) => Some(target),
            HeaderChoice::Forge(_) => None,
        }
    }

    /// The persisted header choice, whether a desktop target or a Forge.
    #[must_use]
    pub fn choice(&self, machine: &str, project: ProjectId) -> Option<HeaderChoice> {
        self.0
            .iter()
            .find(|chosen| chosen.key.is(machine, project))
            .and_then(|chosen| HeaderChoice::from_id(&chosen.editor))
    }

    /// Choose `target` for `project` on `machine`; whether anything changed.
    pub fn set(&mut self, machine: &str, project: ProjectId, target: TargetId) -> bool {
        self.set_choice(machine, project, HeaderChoice::Desktop(target))
    }

    /// Persist a header choice under the existing host and project key.
    pub fn set_choice(&mut self, machine: &str, project: ProjectId, target: HeaderChoice) -> bool {
        if self.choice(machine, project) == Some(target) {
            return false;
        }
        self.0.retain(|chosen| !chosen.key.is(machine, project));
        self.0.push(PreferredEditor {
            key: ProjectKey::new(machine, project),
            editor: target.id().to_owned(),
        });
        let over = self.0.len().saturating_sub(MAX_PREFERRED_EDITORS);
        drop(self.0.drain(..over));
        true
    }
}

impl ProjectKeyed for PreferredEditors {
    fn keep_listed(&mut self, machine: &str, listed: &[ProjectId]) -> bool {
        let before = self.0.len();
        self.0
            .retain(|chosen| chosen.key.machine != machine || listed.contains(&chosen.key.project));
        self.0.len() != before
    }

    fn rename_machine(&mut self, from: &str, to: &str) -> bool {
        let mut any = false;
        for chosen in self
            .0
            .iter_mut()
            .filter(|chosen| chosen.key.machine == from)
        {
            to.clone_into(&mut chosen.key.machine);
            any = true;
        }
        any
    }
}

/// Local desktop editor choices for the opaque Paseo server/project pair.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PaseoEditors(Vec<PaseoEditor>);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct PaseoEditor {
    server: String,
    project: String,
    editor: String,
}

impl PaseoEditors {
    /// The default document omits the empty list.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The explicit editor chosen on this desktop for this project.
    #[must_use]
    pub fn get(&self, server: &str, project: &str) -> Option<TargetId> {
        let choice = self.0.iter().find(|entry| entry.matches(server, project))?;
        TargetId::from_id(&choice.editor).filter(|target| target.kind() == Kind::Editor)
    }

    pub(super) fn set(&mut self, server: &str, project: &str, editor: &str) {
        if ![server, project]
            .iter()
            .all(|id| !id.is_empty() && id.len() <= 4096 && !id.chars().any(char::is_control))
            || !TargetId::from_id(editor).is_some_and(|target| target.kind() == Kind::Editor)
        {
            return;
        }
        self.0.retain(|entry| !entry.matches(server, project));
        self.0.push(PaseoEditor {
            server: server.to_owned(),
            project: project.to_owned(),
            editor: editor.to_owned(),
        });
        let excess = self.0.len().saturating_sub(MAX_PREFERRED_EDITORS);
        drop(self.0.drain(..excess));
    }
}

impl PaseoEditor {
    fn matches(&self, server: &str, project: &str) -> bool {
        self.server == server && self.project == project
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_forge_preference_round_trips_without_becoming_a_folder_editor() {
        let (project, other) = (ProjectId::random(), ProjectId::random());
        let mut preferences = PreferredEditors::default();
        assert!(preferences.set("work", project, TargetId::Zed));
        let forge = HeaderChoice::Forge(ForgeSite::GitLab);
        assert!(preferences.set_choice("work", project, forge));
        assert!(!preferences.set_choice("work", project, forge));
        let saved = serde_json::to_value(&preferences).unwrap();
        assert_eq!(saved[0]["editor"], "gitlab");
        let restored: PreferredEditors = serde_json::from_value(saved).unwrap();
        assert_eq!(restored.choice("work", project), Some(forge));
        assert_eq!(restored.get("work", project), None);
        assert_eq!(restored.choice("elsewhere", project), None);
        assert_eq!(restored.choice("work", other), None);
    }

    #[test]
    fn a_choice_is_kept_per_project_and_machine_and_tidied_with_the_book() {
        let ids = [ProjectId::random(), ProjectId::random()];
        let project = |n: usize| ids[n];
        let mut editors = PreferredEditors::default();
        assert!(editors.set("laptop", project(0), TargetId::Zed));
        assert!(!editors.set("laptop", project(0), TargetId::Zed));
        assert!(editors.set("laptop", project(0), TargetId::VsCode));
        assert!(editors.set("desk", project(0), TargetId::Cursor));
        assert_eq!(editors.get("laptop", project(0)), Some(TargetId::VsCode));
        assert_eq!(editors.get("desk", project(0)), Some(TargetId::Cursor));
        assert_eq!(editors.get("laptop", project(1)), None);
        assert!(editors.rename_machine("laptop", "work"));
        assert_eq!(editors.get("work", project(0)), Some(TargetId::VsCode));
        assert!(editors.keep_listed("work", &[]));
        assert_eq!(editors.get("work", project(0)), None);
        assert!(editors.forget_machine("desk"));
        assert!(editors.is_empty());
    }

    #[test]
    fn the_document_holds_paseo_s_ids_and_an_unknown_one_reads_as_none() {
        let seven = ProjectId::random();
        let project = |_n: usize| seven;
        let mut editors = PreferredEditors::default();
        let _changed = editors.set("laptop", project(7), TargetId::AndroidStudio);
        let json = serde_json::to_value(&editors).unwrap();
        assert_eq!(json[0]["editor"], "android-studio");
        assert_eq!(json[0]["machine"], "laptop");
        let mut newer = json.clone();
        newer[0]["editor"] = "fleet".into();
        let read: PreferredEditors = serde_json::from_value(newer).unwrap();
        assert_eq!(read.get("laptop", project(7)), None);
    }

    #[test]
    fn past_the_cap_the_oldest_choice_goes() {
        let ids: Vec<ProjectId> = (0..=MAX_PREFERRED_EDITORS)
            .map(|_n| ProjectId::random())
            .collect();
        let project = |n: usize| ids[n];
        let mut editors = PreferredEditors::default();
        for n in 0..=MAX_PREFERRED_EDITORS {
            let _changed = editors.set("laptop", project(n), TargetId::Zed);
        }
        assert_eq!(editors.get("laptop", project(0)), None);
        assert_eq!(editors.get("laptop", project(1)), Some(TargetId::Zed));
    }
}
