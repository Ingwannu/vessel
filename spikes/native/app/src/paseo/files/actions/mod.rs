//! Exact selection, prompts and mutation receipts for the Paseo Files tree.

mod view;

use gpui::{Context, FocusHandle, KeyDownEvent, Pixels, Point, Window};
use vessel_app_kit::{MenuState, TextField, dialog::DialogState, virtual_list::Reveal};
use vessel_app_link::paseo::{
    files::{EntryChange, EntryMutation, MutationError, NewEntryKind},
    transport::PaseoConnection,
};
use vessel_app_view::workspace::file_tree::{Listing, TreeRow};
use vessel_proto::workspace::{EntryKind, RelPath};

use super::{FilesPage, Scope};

pub(super) use view::{overlays, toolbar};

pub(super) struct Actions {
    pub(super) focus: FocusHandle,
    pub(super) selected: Option<RelPath>,
    menu: MenuState,
    prompt: Option<Prompt>,
    pending: bool,
    notice: Option<MutationError>,
    visit: u64,
    next_prompt: u64,
}

impl Actions {
    pub(super) fn new(cx: &mut Context<'_, FilesPage>) -> Self {
        Self {
            focus: cx.focus_handle(),
            selected: None,
            menu: MenuState::new(cx),
            prompt: None,
            pending: false,
            notice: None,
            visit: 0,
            next_prompt: 0,
        }
    }

    pub(super) fn reset_workspace(&mut self) {
        self.visit = self.visit.wrapping_add(1);
        self.selected = None;
        self.notice = None;
        self.close_surfaces();
    }

    pub(super) fn close_surfaces(&mut self) {
        self.prompt = None;
        self.menu.close();
    }
}

#[derive(Clone)]
enum Intent {
    Create { parent: RelPath, kind: NewEntryKind },
    Rename(RelPath),
    Delete { path: RelPath, folder: bool },
}

impl Intent {
    fn mutation(&self, name: String) -> EntryMutation {
        match self {
            Self::Create { parent, kind } => EntryMutation::Create {
                parent: parent.clone(),
                name,
                kind: *kind,
            },
            Self::Rename(path) => EntryMutation::Rename {
                path: path.clone(),
                name,
            },
            Self::Delete { path, .. } => EntryMutation::Delete { path: path.clone() },
        }
    }
}

struct Prompt {
    id: u64,
    scope: Scope,
    intent: Intent,
    dialog: DialogState,
    field: Option<TextField>,
    error: Option<MutationError>,
}

impl FilesPage {
    fn entry_ops(&self, cx: &gpui::App) -> bool {
        let Some(scope) = self.scope(cx) else {
            return false;
        };
        matches!(
            &*self.page.client.connection().borrow(),
            PaseoConnection::Connected { generation, server }
                if *generation == scope.generation && server.features.fs_entry_ops
        )
    }

    fn tree_entry(&self, path: &RelPath) -> Option<(usize, bool)> {
        self.rows.iter().enumerate().find_map(|(index, row)| {
            let TreeRow::Entry {
                dir,
                index: entry,
                path: shown,
                ..
            } = row
            else {
                return None;
            };
            if shown != path {
                return None;
            }
            let Listing::Listed(listing) = self.listings.get(dir)? else {
                return None;
            };
            Some((index, listing.entries.get(*entry)?.kind == EntryKind::Dir))
        })
    }

    pub(super) fn select_tree_entry(
        &mut self,
        path: &RelPath,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> bool {
        if self.scope(cx).is_none()
            || self.tree_entry(path).is_none()
            || self.actions.prompt.is_some()
        {
            return false;
        }
        self.actions.selected = Some(path.clone());
        self.actions.focus.focus(window, cx);
        cx.notify();
        true
    }

    pub(super) fn open_tree_menu(
        &mut self,
        path: &RelPath,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self.entry_ops(cx) && !self.actions.pending && self.select_tree_entry(path, window, cx) {
            self.actions.menu.open(at, window, cx);
            cx.notify();
        }
    }

    pub(super) fn tree_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self.actions.prompt.is_some() || self.actions.menu.is_open() || self.scope(cx).is_none()
        {
            return;
        }
        let key = &event.keystroke;
        let modifiers = key.modifiers;
        if modifiers.control || modifiers.platform || modifiers.alt {
            return;
        }
        let selected = self.actions.selected.clone();
        match key.key.as_str() {
            "up" | "down" if !modifiers.shift => {
                let current = selected
                    .as_ref()
                    .and_then(|path| self.tree_entry(path))
                    .map(|(index, _)| index);
                let index = if key.key == "up" {
                    self.rows.iter().enumerate().rev().find(|(index, row)| {
                        current.is_none_or(|current| *index < current)
                            && matches!(row, TreeRow::Entry { .. })
                    })
                } else {
                    self.rows.iter().enumerate().find(|(index, row)| {
                        current.is_none_or(|current| *index > current)
                            && matches!(row, TreeRow::Entry { .. })
                    })
                };
                if let Some((index, TreeRow::Entry { path, .. })) = index {
                    self.actions.selected = Some(path.clone());
                    self.list.reveal(index, Reveal::Nearest);
                    cx.notify();
                }
            }
            "enter" if !modifiers.shift => {
                let Some(path) = selected else { return };
                match self.tree_entry(&path) {
                    Some((_, true)) => self.toggle_folder(&path, cx),
                    Some((_, false)) => self.open_path(path, window, cx),
                    None => return,
                }
            }
            "f2" if !modifiers.shift && !event.is_held => {
                let Some(path) = selected else { return };
                self.begin_entry_prompt(Intent::Rename(path), window, cx);
            }
            "delete" if !modifiers.shift && !event.is_held => {
                let Some(path) = selected else { return };
                let Some((_, folder)) = self.tree_entry(&path) else {
                    return;
                };
                self.begin_entry_prompt(Intent::Delete { path, folder }, window, cx);
            }
            "f10" if modifiers.shift && !event.is_held => {
                let Some(path) = selected else { return };
                self.open_tree_menu(&path, window.mouse_position(), window, cx);
            }
            _ => return,
        }
        cx.stop_propagation();
    }

    fn begin_entry_prompt(
        &mut self,
        intent: Intent,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(scope) = self.scope(cx) else { return };
        if !self.entry_ops(cx)
            || self.actions.pending
            || self.actions.prompt.is_some()
            || !self.intent_matches_tree(&intent)
        {
            return;
        }
        self.actions.next_prompt = self.actions.next_prompt.wrapping_add(1);
        let id = self.actions.next_prompt;
        let dialog = DialogState::new(cx);
        dialog.focus(window, cx);
        let field = match &intent {
            Intent::Delete { .. } => None,
            Intent::Create { .. } | Intent::Rename(_) => {
                let field = TextField::new(
                    "Name",
                    move |page: &mut Self, name, window, cx| {
                        page.submit_entry(id, name, window, cx);
                    },
                    window,
                    cx,
                );
                field.set_accessible_label("Name", cx);
                if let Intent::Rename(path) = &intent {
                    field.set_text(path.file_name().unwrap_or_default(), window, cx);
                }
                field.focus(window, cx);
                field.select_all(window, cx);
                Some(field)
            }
        };
        self.actions.notice = None;
        self.actions.prompt = Some(Prompt {
            id,
            scope,
            intent,
            dialog,
            field,
            error: None,
        });
        cx.notify();
    }

    fn intent_matches_tree(&self, intent: &Intent) -> bool {
        match intent {
            Intent::Create { parent, .. } => {
                parent.is_root() || self.tree_entry(parent).is_some_and(|(_, folder)| folder)
            }
            Intent::Rename(path) => self.tree_entry(path).is_some(),
            Intent::Delete { path, folder } => self
                .tree_entry(path)
                .is_some_and(|(_, shown_folder)| shown_folder == *folder),
        }
    }

    fn dismiss_entry_dialog(&mut self, id: u64, window: &mut Window, cx: &mut Context<'_, Self>) {
        if self.actions.pending
            || self
                .actions
                .prompt
                .as_ref()
                .is_none_or(|prompt| prompt.id != id)
        {
            return;
        }
        if let Some(prompt) = self.actions.prompt.take() {
            prompt.dialog.dismissed(window, cx);
            self.actions.focus.focus(window, cx);
            cx.notify();
        }
    }

    fn submit_entry(
        &mut self,
        id: u64,
        name: String,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(prompt) = self.actions.prompt.as_ref() else {
            return;
        };
        if self.actions.pending
            || prompt.id != id
            || self.scope(cx).as_ref() != Some(&prompt.scope)
            || !self.intent_matches_tree(&prompt.intent)
        {
            return;
        }
        let scope = prompt.scope.clone();
        let mutation = prompt.intent.mutation(name);
        let visit = self.actions.visit;
        self.actions.pending = true;
        cx.notify();

        let client = self.page.client.clone();
        let request = scope.clone();
        let task = self.page.runtime.spawn(async move {
            request
                .workspace
                .directory
                .mutate_entry(&client, request.generation, &mutation)
                .await
        });
        cx.spawn_in(window, async move |this, cx| {
            let result = task.await.unwrap_or(Err(MutationError::Unconfirmed));
            let _gone = this.update_in(cx, |page, window, cx| {
                page.entry_result(&scope, visit, id, result, window, cx);
            });
        })
        .detach();
    }

    fn entry_result(
        &mut self,
        scope: &Scope,
        visit: u64,
        id: u64,
        result: Result<EntryChange, MutationError>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.actions.pending = false;
        if !self.workspace_is_current(&scope.workspace, cx) {
            cx.notify();
            return;
        }
        if self.actions.visit != visit {
            self.refresh_tree(cx);
            return;
        }
        let retry_form = self.scope(cx).as_ref() == Some(scope)
            && matches!(
                result,
                Err(MutationError::InvalidName | MutationError::Exists)
            );
        if retry_form
            && let Some(prompt) = self
                .actions
                .prompt
                .as_mut()
                .filter(|prompt| prompt.id == id)
        {
            prompt.error = result.err();
            cx.notify();
            return;
        }
        self.dismiss_entry_dialog(id, window, cx);
        match result {
            Ok(change) => self.apply_entry_change(change),
            Err(error) => self.actions.notice = Some(error),
        }
        self.refresh_tree(cx);
    }

    fn apply_entry_change(&mut self, change: EntryChange) {
        match change {
            EntryChange::Created(path) => {
                if let Some(parent) = path.parent().filter(|parent| !parent.is_root()) {
                    let _added = self.expanded.insert(parent);
                }
                self.actions.selected = Some(path);
            }
            EntryChange::Renamed { from, to } => {
                self.expanded = self
                    .expanded
                    .iter()
                    .filter_map(|path| moved_path(path, &from, &to))
                    .collect();
                self.actions.selected = Some(to);
            }
            EntryChange::Deleted(path) => {
                self.expanded.retain(|folder| !folder.starts_with(&path));
                self.actions.selected = path.parent().filter(|parent| !parent.is_root());
            }
        }
    }
}

fn moved_path(path: &RelPath, from: &RelPath, to: &RelPath) -> Option<RelPath> {
    if !path.starts_with(from) {
        return Some(path.clone());
    }
    let mut target = to.clone();
    for part in path.parts().skip(from.parts().count()) {
        target = target.child(part).ok()?;
    }
    Some(target)
}
