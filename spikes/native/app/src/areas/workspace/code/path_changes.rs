//! Settle Explorer path changes and refresh the tree. Acknowledged renames
//! retain expansion but fetch listings and sort facts under the new paths.

use vessel_app_link::workspace::PathChange;
use vessel_app_view::workspace::{
    file_scope::FileScope, file_ticket::FileTicket, problem::Problem,
};
use vessel_proto::workspace::{CreateDir, DeletePath, RelPath, RenamePath};

use super::Files;
use crate::shell::Shell;

pub(super) struct Pending {
    machine: String,
    request: RenamePath,
    origin: Option<(FileScope, FileTicket)>,
}

impl Shell {
    pub(super) fn admit_tree_rename(&mut self, machine: &str, rename: &RenamePath) -> bool {
        let panel = &mut self.areas.workspace.code;
        let origin = panel.scoped_root_origin();
        let retired = origin.is_none()
            && panel
                .target
                .as_ref()
                .is_some_and(|target| target.receipt.is_some());
        if retired || panel.files.actions.rename.is_some() {
            return false;
        }
        // The legacy answer echoes the request rather than an operation ID.
        // Keep one rename in flight even if the displayed checkout changes.
        panel.files.actions.rename = Some(Pending {
            machine: machine.to_owned(),
            request: rename.clone(),
            origin,
        });
        true
    }

    fn settle_tree_rename(&mut self, machine: &str, rename: &RenamePath) -> bool {
        let panel = &mut self.areas.workspace.code;
        let Some(pending) = panel
            .files
            .actions
            .rename
            .take_if(|pending| pending.machine == machine && pending.request == *rename)
        else {
            return false;
        };
        panel.root() == Some((machine, &rename.root))
            && panel.scoped_root_origin() == pending.origin
    }

    /// A change of a path answered: list its folder again (and the old
    /// one's, for a move), or say why not.
    pub(in crate::areas::workspace) fn path_changed(
        &mut self,
        machine: &str,
        change: &PathChange,
        result: Result<(), Problem>,
    ) {
        if let PathChange::Rename(rename) = change
            && !self.settle_tree_rename(machine, rename)
        {
            return;
        }
        let words = self.words();
        let files = &mut self.areas.workspace.code.files;
        if let Err(problem) = result {
            files.actions.refused = Some(words.problem(&problem));
            return;
        }
        files.actions.refused = None;
        files.actions.editing = None;
        let touched: Vec<RelPath> = match change {
            PathChange::CreateDir(CreateDir { path, .. })
            | PathChange::CreateFile { path, .. }
            | PathChange::Delete(DeletePath { path, .. }) => vec![path.clone()],
            PathChange::Rename(RenamePath { from, to, .. }) => vec![from.clone(), to.clone()],
        };
        if files
            .viewer
            .as_ref()
            .is_some_and(|viewer| touched.contains(&viewer.path))
            && !matches!(change, PathChange::CreateFile { .. })
        {
            files.viewer = None;
        }
        let mut folders: Vec<RelPath> = touched
            .iter()
            .map(|path| path.parent().unwrap_or_else(RelPath::root))
            .collect();
        if let PathChange::Rename(rename) = change {
            folders.extend(files.follow_renamed_branch(rename));
        }
        folders.sort_unstable();
        folders.dedup();
        for dir in &folders {
            let _was = files.listings.remove(dir);
        }
        for dir in &folders {
            self.read_folder(dir);
        }
        if let PathChange::CreateFile { path, .. } = change {
            self.open_file_at_quietly(path.clone());
        }
    }
}

impl Files {
    /// Expansion is presentation state. Reuse it component by component
    /// while dropping cached results that described the old disk paths.
    fn follow_renamed_branch(&mut self, rename: &RenamePath) -> Vec<RelPath> {
        let RenamePath { from, to, .. } = rename;
        let moved: Vec<RelPath> = self
            .open
            .extract_if(|path| path.starts_with(from))
            .filter_map(|path| {
                let suffix = path.as_str().strip_prefix(from.as_str())?;
                format!("{}{suffix}", to.as_str()).parse().ok()
            })
            .collect();
        self.open.retain(|path| !path.starts_with(to));
        self.open.extend(moved.iter().cloned());

        let unaffected = |path: &RelPath| !path.starts_with(from) && !path.starts_with(to);
        self.listings.retain(|path, _| unaffected(path));
        self.facts.retain(|path, _| unaffected(path));
        self.refused.retain(unaffected);
        moved
    }
}
