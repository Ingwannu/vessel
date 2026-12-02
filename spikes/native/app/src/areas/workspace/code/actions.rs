//! A tree entry's actions (Paseo's `components/file-actions-menu.tsx`, opened
//! by a right click on a row as Paseo's `ContextMenuTrigger`): its groups
//! in Paseo's order with a hairline between them (open; create; reference;
//! manage; destructive), a new file's, a new folder's or a new name typed
//! in a row of the tree in place (Paseo's inline entry), and a delete
//! confirmed in the kit's dialog with Paseo's words.
//!
//! [Decision Log]
//! - Purpose: make, rename and delete files and folders, and hand a path
//!   to the conversation, from the tree, as Paseo's Files does.
//! - Constraint: the node moves and deletes inside the root only and
//!   never over an existing path (`file.rename`, `file.delete`); a new
//!   file is a write that expects nothing there.
//! - Choice: Paseo's menu items that the node can do. A folder's "Open
//!   in <editor>" and any entry's "Reveal in <file manager>" are offered
//!   when the machine is this computer (TRACKER 467, ADR 0123,
//!   `open_targets`); "Open to side" is left out (there is no second
//!   pane). "Duplicate" (`file.duplicate`) and a file's "Download"
//!   (`file.read_bytes`, `download.rs`) are offered only by a machine with
//!   the file panels' calls (ADR 0105), as Paseo hides Duplicate without
//!   `fsEntryDuplicateEnabled`; a duplicate's folder is listed again
//!   (Paseo also selects the copy; this tree has no selected row). "Add to
//!   chat" puts the path, as `@path`, at the end of the session's draft
//!   (Paseo attaches a chip; the draft here is text).
//! - Cost: a rename or a new entry is typed in the tree, so the tree's
//!   rows carry one extra row while it is typed.

use vessel_app_kit::dialog::DialogState;
use vessel_app_kit::ui::{ClipboardItem, Context, Pixels, Point, Window};
use vessel_app_kit::{MenuState, TextField};
use vessel_app_link::workspace::{Ask, FileAsk, PathChange};
use vessel_app_view::open_targets::{Request, TargetId};
use vessel_app_view::workspace::file_tree::TreeRow;
use vessel_app_view::workspace::problem::Problem;
use vessel_proto::workspace::panel_files::{DuplicateFileEntry, DuplicatedFileEntry};
use vessel_proto::workspace::{CreateDir, DeletePath, RelPath, RenamePath};

use crate::areas::workspace::OpenOrigin;
use crate::shell::Shell;

mod menu_items;
pub(super) use menu_items::{group, items_for};

/// What is typed in the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum EditKind {
    /// A new file in this folder.
    NewFile(RelPath),
    /// A new folder in this folder.
    NewFolder(RelPath),
    /// A new name for this entry.
    Rename(RelPath),
}

/// A name being typed.
pub(super) struct Editing {
    pub(super) kind: EditKind,
    pub(super) field: TextField,
}

/// The entry a menu was opened on.
#[derive(Debug, Clone)]
pub(super) struct Target {
    pub(super) path: RelPath,
    pub(super) folder: bool,
    pub(super) open: bool,
    /// Its machine has the file panels' calls (`file.duplicate`).
    pub(super) panels: bool,
    /// The file source that was present when the Download menu was opened.
    download: Option<super::download::Source>,
    /// The editor a folder opens in, on this computer (TRACKER 467).
    pub(super) editor: Option<TargetId>,
    /// The file manager an entry is revealed in, on this computer.
    pub(super) manager: Option<TargetId>,
    location: Option<OpenLocation>,
}

/// The root acquisition and session the context menu was drawn for.
#[derive(Debug, Clone, PartialEq, Eq)]
struct OpenLocation {
    workspace: super::super::open_targets::Shown,
    cwd: std::path::PathBuf,
    source: Option<(
        vessel_app_view::workspace::file_scope::FileScope,
        vessel_app_view::workspace::file_ticket::FileTicket,
    )>,
}

/// One action of the menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Action {
    OpenFile,
    CollapseFolder,
    OpenInEditor,
    NewFile,
    NewFolder,
    CopyPath,
    CopyRelativePath,
    Reveal,
    Download,
    AddToChat,
    Rename,
    Duplicate,
    Delete,
}

/// The tree's actions' state.
pub(super) struct Actions {
    pub(super) menu: MenuState,
    pub(super) target: Option<Target>,
    pub(super) editing: Option<Editing>,
    /// A delete waiting for its confirm: the entry and whether a folder.
    pub(super) deleting: Option<(RelPath, bool)>,
    pub(super) dialog: DialogState,
    /// Why the last change was refused (the machine's reason).
    pub(super) refused: Option<String>,
    /// A scoped retry of the root listing, fenced from ordinary refresh replies.
    pub(super) root_retry: Option<vessel_app_link::workspace::code_source::Request>,
    /// The existing rename call owns its original checkout until it answers.
    pub(super) rename: Option<super::path_changes::Pending>,
}

impl Actions {
    pub(super) fn new(cx: &mut Context<'_, Shell>) -> Self {
        Self {
            menu: MenuState::new(cx),
            target: None,
            editing: None,
            deleting: None,
            dialog: DialogState::new(cx),
            refused: None,
            root_retry: None,
            rename: None,
        }
    }
}

/// Where the row being typed sits among the tree's rows: its index and
/// whether it takes the place of the row there (a rename) or comes
/// before it (a new entry, first in its folder).
pub(super) fn edit_slot(rows: &[TreeRow], kind: &EditKind) -> Option<(usize, bool)> {
    let entry_at = |path: &RelPath| {
        rows.iter().position(|row| match row {
            TreeRow::Entry { path: at, .. } => at == path,
            TreeRow::Loading { .. }
            | TreeRow::Failed { .. }
            | TreeRow::More { .. }
            | TreeRow::Empty { .. } => false,
        })
    };
    match kind {
        EditKind::Rename(path) => entry_at(path).map(|index| (index, true)),
        EditKind::NewFile(dir) | EditKind::NewFolder(dir) => {
            if dir.is_root() {
                Some((0, false))
            } else {
                entry_at(dir).map(|index| (index.saturating_add(1), false))
            }
        }
    }
}

impl Shell {
    /// Open the menu on an entry, at the pointer.
    pub(super) fn open_file_actions(
        &mut self,
        path: RelPath,
        folder: bool,
        open: bool,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let panels = self.code_panels_offered();
        let location = self.file_open_location();
        let (editor, manager) = if location.is_some() {
            self.files_open_targets(cx)
        } else {
            (None, None)
        };
        let download = if panels && !folder {
            self.areas.workspace.code.download_source()
        } else {
            None
        };
        let actions = &mut self.areas.workspace.code.files.actions;
        actions.target = Some(Target {
            path,
            folder,
            open,
            panels,
            download,
            editor,
            manager,
            location,
        });
        actions.menu.open(at, window, cx);
        cx.notify();
    }

    pub(super) fn file_action(
        &mut self,
        action: Action,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(target) = self.areas.workspace.code.files.actions.target.take() else {
            return;
        };
        self.areas.workspace.code.files.actions.menu.close();
        let labels = self.words().labels();
        match action {
            Action::OpenFile => self.open_file_at(target.path, None, cx),
            Action::CollapseFolder => {
                // The explicit menu action resets the whole branch. A row
                // click folds just that row so reopening restores its shape.
                let files = &mut self.areas.workspace.code.files;
                files.open.retain(|path| !path.starts_with(&target.path));
                files.relist();
            }
            Action::NewFile | Action::NewFolder | Action::Rename => {
                let kind = match action {
                    Action::NewFile => EditKind::NewFile(target.path.clone()),
                    Action::NewFolder => EditKind::NewFolder(target.path.clone()),
                    Action::Rename
                    | Action::OpenFile
                    | Action::CollapseFolder
                    | Action::OpenInEditor
                    | Action::CopyPath
                    | Action::CopyRelativePath
                    | Action::Reveal
                    | Action::Download
                    | Action::AddToChat
                    | Action::Duplicate
                    | Action::Delete => EditKind::Rename(target.path.clone()),
                };
                if !matches!(kind, EditKind::Rename(_)) && !target.open {
                    self.toggle_folder(&target.path, cx);
                }
                let field = TextField::new(
                    labels.name_placeholder,
                    |shell: &mut Shell, text, _window, cx| shell.finish_edit(&text, cx),
                    window,
                    cx,
                );
                if let EditKind::Rename(path) = &kind {
                    field.set_text(path.file_name().unwrap_or_default(), window, cx);
                }
                field.focus(window, cx);
                let files = &mut self.areas.workspace.code.files;
                files.actions.refused = None;
                files.actions.editing = Some(Editing { kind, field });
                files.relist();
            }
            Action::CopyPath | Action::CopyRelativePath => {
                let relative = target.path.as_str().to_owned();
                let text = match (action, self.areas.workspace.code.cwd()) {
                    (Action::CopyPath, Some(cwd)) => cwd.join(&relative).display().to_string(),
                    _ => relative,
                };
                cx.write_to_clipboard(ClipboardItem::new_string(text));
            }
            Action::AddToChat => {
                let composer = &self.areas.session.composer;
                let draft = composer.text(cx);
                let mention = format!("@{} ", target.path.as_str());
                let text = if draft.is_empty() || draft.ends_with(char::is_whitespace) {
                    format!("{draft}{mention}")
                } else {
                    format!("{draft} {mention}")
                };
                composer.set_text(&text, window, cx);
                composer.focus(window, cx);
                self.code_handed_to_composer(window);
            }
            Action::OpenInEditor | Action::Reveal => self.open_entry(&target, action, cx),
            Action::Download => self.choose_download(target.path, target.download, cx),
            Action::Duplicate => {
                let root = self
                    .areas
                    .workspace
                    .code
                    .root()
                    .map(|(machine, root)| (machine.to_owned(), *root));
                if let Some((machine, root)) = root {
                    let ask = DuplicateFileEntry {
                        root,
                        path: target.path,
                    };
                    self.ask(&machine, Ask::File(FileAsk::Duplicate(ask)));
                }
            }
            Action::Delete => {
                let actions = &mut self.areas.workspace.code.files.actions;
                actions.deleting = Some((target.path, target.folder));
                actions.dialog.focus(window, cx);
            }
        }
        cx.notify();
    }

    /// A folder opened in the editor, or an entry revealed, on this
    /// computer: the session's folder is the root the paths must stay in.
    fn open_entry(&self, target: &Target, action: Action, cx: &mut Context<'_, Self>) {
        let Some(location) = self
            .file_open_location()
            .filter(|at| target.location.as_ref() == Some(at))
        else {
            return;
        };
        let root = location.workspace.root;
        let entry = location.cwd.join(target.path.as_str());
        let (editor, manager) = self.files_open_targets(cx);
        let (with, folder, file, origin) = if action == Action::OpenInEditor {
            (
                target.editor.filter(|target| Some(*target) == editor),
                entry,
                None,
                OpenOrigin::Editor,
            )
        } else {
            (
                target.manager.filter(|target| Some(*target) == manager),
                root.clone(),
                Some(entry),
                OpenOrigin::Reveal,
            )
        };
        let Some(with) = with else {
            return;
        };
        let request = Request {
            root,
            folder,
            file,
            line: None,
            column: None,
        };
        self.open_in_target(with, request, origin, cx);
    }

    fn file_open_location(&self) -> Option<OpenLocation> {
        let panel = &self.areas.workspace.code;
        let target = panel.target.as_ref()?;
        let workspace = self.shown_workspace()?;
        if !panel.open
            || panel.tab != super::Tab::Files
            || panel.files.viewer.is_some()
            || target.machine != workspace.machine
            || target.session != workspace.session
        {
            return None;
        }
        let source = panel.scoped_root_origin();
        if target.receipt.is_some()
            && source
                .as_ref()
                .is_none_or(|(scope, _)| scope.connection() != &workspace.connection)
        {
            return None;
        }
        Some(OpenLocation {
            workspace,
            cwd: panel.cwd()?.to_path_buf(),
            source,
        })
    }

    /// The name typed: make the entry or rename it.
    fn finish_edit(&mut self, text: &str, cx: &mut Context<'_, Self>) {
        let name = text.trim();
        let name_refused = self.words().labels().name_refused;
        let panel = &mut self.areas.workspace.code;
        let Some((machine, root)) = panel
            .root()
            .map(|(machine, root)| (machine.to_owned(), *root))
        else {
            return;
        };
        let Some(editing) = panel.files.actions.editing.as_ref() else {
            return;
        };
        let target = match &editing.kind {
            EditKind::NewFile(dir) | EditKind::NewFolder(dir) => dir.child(name),
            EditKind::Rename(path) => path.parent().unwrap_or_else(RelPath::root).child(name),
        };
        let Ok(target) = target else {
            panel.files.actions.refused = Some(name_refused.to_owned());
            cx.notify();
            return;
        };
        let change = match &editing.kind {
            EditKind::NewFile(_) => PathChange::CreateFile { root, path: target },
            EditKind::NewFolder(_) => PathChange::CreateDir(CreateDir { root, path: target }),
            EditKind::Rename(path) => PathChange::Rename(RenamePath {
                root,
                from: path.clone(),
                to: target,
            }),
        };
        if let PathChange::Rename(rename) = &change
            && !self.admit_tree_rename(&machine, rename)
        {
            return;
        }
        self.ask(&machine, Ask::File(FileAsk::Path(change)));
        cx.notify();
    }

    pub(super) fn cancel_edit(&mut self, cx: &mut Context<'_, Self>) {
        let files = &mut self.areas.workspace.code.files;
        files.actions.editing = None;
        files.relist();
        cx.notify();
    }

    pub(super) fn confirm_delete(&mut self, cx: &mut Context<'_, Self>) {
        let panel = &mut self.areas.workspace.code;
        let Some((machine, root)) = panel
            .root()
            .map(|(machine, root)| (machine.to_owned(), *root))
        else {
            return;
        };
        let Some((path, folder)) = panel.files.actions.deleting.take() else {
            return;
        };
        self.ask(
            &machine,
            Ask::File(FileAsk::Path(PathChange::Delete(DeletePath {
                root,
                path,
                recursive: folder,
            }))),
        );
        cx.notify();
    }

    /// A duplicate answered: the copy's folder is listed again, or the
    /// machine's reason is shown over the tree.
    pub(in crate::areas::workspace) fn entry_duplicated(
        &mut self,
        ask: &DuplicateFileEntry,
        result: Result<DuplicatedFileEntry, Problem>,
    ) {
        let words = self.words();
        let panel = &mut self.areas.workspace.code;
        if panel.root().map(|(_, root)| root) != Some(&ask.root) {
            return;
        }
        let actions = &mut panel.files.actions;
        let copy = match result {
            Ok(copy) => copy,
            Err(problem) => {
                actions.refused = Some(words.problem(&problem));
                return;
            }
        };
        actions.refused = None;
        let dir = copy.path.parent().unwrap_or_else(RelPath::root);
        let _was = panel.files.listings.remove(&dir);
        self.read_folder(&dir);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(folder: bool, panels: bool) -> Target {
        Target {
            path: "src/main.rs".parse().unwrap(),
            folder,
            open: false,
            panels,
            download: None,
            editor: None,
            manager: None,
            location: None,
        }
    }

    #[test]
    fn open_in_and_reveal_take_paseo_s_places_on_this_computer_only() {
        let mut folder = target(true, true);
        folder.open = true;
        assert!(!items_for(&folder).contains(&Action::OpenInEditor));
        assert!(!items_for(&folder).contains(&Action::Reveal));
        folder.editor = Some(TargetId::Zed);
        folder.manager = Some(TargetId::FileManager);
        let items = items_for(&folder);
        let at = |action| items.iter().position(|item| *item == action);
        assert_eq!(
            at(Action::OpenInEditor),
            at(Action::CollapseFolder).map(|at| at.saturating_add(1))
        );
        assert_eq!(
            at(Action::Reveal),
            at(Action::CopyRelativePath).map(|at| at.saturating_add(1))
        );
        assert_eq!(group(Action::OpenInEditor), group(Action::CollapseFolder));
        assert_eq!(group(Action::Reveal), group(Action::CopyPath));
        // A file is revealed but never opened in the editor from here
        // (Paseo offers "Open in" on folders only).
        let mut file = target(false, true);
        file.editor = Some(TargetId::Zed);
        file.manager = Some(TargetId::Finder);
        let items = items_for(&file);
        assert!(!items.contains(&Action::OpenInEditor));
        let at = |action| items.iter().position(|item| *item == action);
        assert_eq!(
            at(Action::Reveal),
            at(Action::CopyRelativePath).map(|at| at.saturating_add(1))
        );
        assert_eq!(
            at(Action::Download),
            at(Action::Reveal).map(|at| at.saturating_add(1))
        );
    }

    #[test]
    fn a_file_s_download_comes_before_add_to_chat_in_the_reference_group() {
        let items = items_for(&target(false, true));
        let relative = items
            .iter()
            .position(|item| *item == Action::CopyRelativePath);
        let download = items.iter().position(|item| *item == Action::Download);
        assert_eq!(download, relative.map(|at| at.saturating_add(1)));
        assert_eq!(
            items.get(download.unwrap_or_default().saturating_add(1)),
            Some(&Action::AddToChat)
        );
        assert_eq!(group(Action::Download), group(Action::CopyPath));
        assert!(!items_for(&target(true, true)).contains(&Action::Download));
        assert!(!items_for(&target(false, false)).contains(&Action::Download));
    }

    #[test]
    fn duplicate_follows_rename_in_paseo_s_manage_group_on_a_machine_with_it() {
        for folder in [false, true] {
            let items = items_for(&target(folder, true));
            let rename = items.iter().position(|item| *item == Action::Rename);
            let duplicate = items.iter().position(|item| *item == Action::Duplicate);
            assert_eq!(duplicate, rename.map(|at| at.saturating_add(1)));
            assert_eq!(items.last(), Some(&Action::Delete));
            assert_eq!(group(Action::Duplicate), group(Action::Rename));
            assert!(!items_for(&target(folder, false)).contains(&Action::Duplicate));
        }
    }
}

#[cfg(test)]
#[cfg(not(target_arch = "wasm32"))]
#[path = "rename_tests.rs"]
mod rename_tests;
