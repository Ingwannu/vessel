//! Reconcile open folders and the editor with a fresh observation of the checkout.

use vessel_app_link::workspace::{Ask, FileAsk};
use vessel_app_view::workspace::editor::Step;
use vessel_app_view::workspace::file_tree::Listing;
use vessel_app_view::workspace::problem::Problem;
use vessel_proto::workspace::{DirListing, ListDir, ReadFile, RelPath};

use crate::areas::workspace::code::editing;
use crate::shell::Shell;

impl Shell {
    /// Ask again for every folder listed and the file shown, what is shown
    /// kept until each answers (`code_git_changed`).
    pub(in crate::areas::workspace::code) fn reread_files(&mut self) {
        let panel = &mut self.areas.workspace.code;
        let Some((machine, root)) = panel
            .root()
            .map(|(machine, root)| (machine.to_owned(), *root))
        else {
            return;
        };
        let folders: Vec<RelPath> = panel
            .files
            .listings
            .keys()
            .filter(|dir| !dir.is_root() || panel.files.actions.root_retry.is_none())
            .cloned()
            .collect();
        for dir in folders {
            self.ask(
                &machine,
                Ask::File(FileAsk::List(ListDir {
                    root,
                    dir,
                    ignored: true,
                })),
            );
        }
        self.reread_shown_file();
    }

    /// Ask again for the file shown (a git write, or its watch saw a
    /// change): the editor meets the disk, a clean buffer following it and
    /// a modified one showing the conflict (Paseo's `reconcile`); a file
    /// shown read-only is read again.
    pub(in crate::areas::workspace::code) fn reread_shown_file(&mut self) {
        let panel = &mut self.areas.workspace.code;
        let Some((machine, root)) = panel
            .root()
            .map(|(machine, root)| (machine.to_owned(), *root))
        else {
            return;
        };
        let scope = panel.file_scope(root);
        let Some(viewer) = panel.files.viewer.as_mut().filter(|viewer| {
            viewer.document.reads == 0
                && (viewer.document.scope.is_none() || viewer.document.scope == scope)
        }) else {
            return;
        };
        let path = viewer.path.clone();
        if let Some(editing) = viewer.edit.as_mut() {
            if let Step::Read { .. } = editing.model.reconcile() {
                self.send_document_read(&machine, editing::whole_read(root, path));
            }
            return;
        }
        self.send_document_read(
            &machine,
            ReadFile {
                root,
                path,
                offset: 0,
                limit: None,
            },
        );
    }

    /// A folder's entries arrived.
    pub(in crate::areas::workspace) fn folder_read(
        &mut self,
        ask: &ListDir,
        result: Result<DirListing, Problem>,
    ) {
        let words = self.words();
        let panel = &mut self.areas.workspace.code;
        if panel.root().map(|(_, root)| root) != Some(&ask.root)
            || (ask.dir.is_root() && panel.files.actions.root_retry.is_some())
        {
            return;
        }
        let listing = match result {
            Ok(listing) => Listing::Listed(listing),
            // The sentence is the panel's (`labels.list_failed`); the
            // node's reason is shown under it.
            Err(problem) => Listing::Failed(words.problem(&problem)),
        };
        let listed = matches!(listing, Listing::Listed(_));
        let _was = panel.files.listings.insert(ask.dir.clone(), listing);
        panel.files.relist();
        // A new look at the folder: its times and sizes again, when the
        // order needs them, and those of folders refused before (`sort.rs`).
        if listed {
            self.inspect_folder(&ask.dir);
            self.inspect_refused();
        }
    }
}
