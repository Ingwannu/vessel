//! Paseo Files page. The shell supplies the selected daemon and workspace.

mod actions;
mod document;
mod os_actions;
mod tree;

use std::collections::{HashMap, HashSet};

use gpui::{AnyView, App, AppContext as _, Context, Render, Subscription, Task, Window};
use vessel_app_kit::theme::spacing;
use vessel_app_kit::ui::{IntoElement, ParentElement as _, Styled as _, div};
use vessel_app_kit::{Tokens, VirtualList};
use vessel_app_link::paseo::{
    files::{FilesError, WorkspaceDirectory},
    transport::{PaseoConnection, PaseoGeneration},
};
use vessel_app_view::{
    prefs::ExplorerSort,
    workspace::file_tree::{Listing, Sorting, TreeRow, tree_rows},
};
use vessel_proto::workspace::RelPath;

use super::{PageContext, Selection};
use document::Document;

pub(super) fn mount(page: &PageContext, _window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| FilesPage::new(page.clone(), cx)).into()
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Workspace {
    id: String,
    directory: WorkspaceDirectory,
}

impl Workspace {
    fn selected(selection: &Selection) -> Result<Option<Self>, FilesError> {
        let (Some(id), Some(cwd)) = (&selection.workspace_id, &selection.workspace_cwd) else {
            return Ok(None);
        };
        Ok(Some(Self {
            id: id.clone(),
            directory: WorkspaceDirectory::new(cwd.clone())?,
        }))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Scope {
    workspace: Workspace,
    generation: PaseoGeneration,
}

struct FilesPage {
    page: PageContext,
    selection: Result<Option<Workspace>, FilesError>,
    generation: Option<PaseoGeneration>,
    /// Discard delayed reads even if the same workspace is quickly reselected.
    listing_epoch: u64,
    listings: HashMap<RelPath, Listing>,
    expanded: HashSet<RelPath>,
    rows: Vec<TreeRow>,
    list: VirtualList,
    documents: HashMap<Workspace, Document>,
    next_opening: u64,
    actions: actions::Actions,
    os_actions: os_actions::State,
    _selection: Subscription,
    _connection: Task<()>,
}

impl FilesPage {
    fn new(page: PageContext, cx: &mut Context<'_, Self>) -> Self {
        let selection = Workspace::selected(page.selection.read(cx));
        let observe = cx.observe(&page.selection, |this, selection, cx| {
            let selection = Workspace::selected(selection.read(cx));
            this.select(selection, cx);
        });
        let mut connection = page.client.connection();
        let generation = connected(&connection.borrow_and_update());
        let watch = cx.spawn(async move |this, cx| {
            while connection.changed().await.is_ok() {
                let generation = connected(&connection.borrow_and_update());
                if this
                    .update(cx, |this, cx| this.connection_changed(generation, cx))
                    .is_err()
                {
                    break;
                }
            }
        });
        let mut files = Self {
            page,
            selection,
            generation,
            listing_epoch: 0,
            listings: HashMap::new(),
            expanded: HashSet::new(),
            rows: Vec::new(),
            list: VirtualList::new(false),
            documents: HashMap::new(),
            next_opening: 0,
            actions: actions::Actions::new(cx),
            os_actions: os_actions::State::default(),
            _selection: observe,
            _connection: watch,
        };
        files.refresh_tree(cx);
        files
    }

    fn workspace(&self) -> Option<&Workspace> {
        self.selection.as_ref().ok()?.as_ref()
    }

    fn workspace_is_current(&self, workspace: &Workspace, cx: &App) -> bool {
        Workspace::selected(self.page.selection.read(cx))
            .ok()
            .flatten()
            .as_ref()
            == Some(workspace)
    }

    fn scope(&self, cx: &App) -> Option<Scope> {
        let workspace = self.workspace()?;
        let generation = self.generation?;
        if !self.workspace_is_current(workspace, cx)
            || connected(&self.page.client.connection().borrow()) != Some(generation)
        {
            return None;
        }
        Some(Scope {
            workspace: workspace.clone(),
            generation,
        })
    }

    fn select(
        &mut self,
        selection: Result<Option<Workspace>, FilesError>,
        cx: &mut Context<'_, Self>,
    ) {
        if selection == self.selection {
            return;
        }
        // Keep drafts and outstanding write receipts associated with their
        // original workspace when the user browses a different checkout.
        if let Some(old) = self.workspace().cloned()
            && self
                .documents
                .get(&old)
                .is_some_and(|document| !document.retain_on_switch(cx))
        {
            let _previous = self.documents.remove(&old);
        }
        self.selection = selection;
        self.actions.reset_workspace();
        self.expanded.clear();
        self.refresh_tree(cx);
    }

    fn connection_changed(
        &mut self,
        generation: Option<PaseoGeneration>,
        cx: &mut Context<'_, Self>,
    ) {
        if generation == self.generation {
            return;
        }
        self.generation = generation;
        self.actions.close_surfaces();
        for document in self.documents.values_mut() {
            document.interrupted_read();
        }
        self.refresh_tree(cx);
    }

    fn refresh_tree(&mut self, cx: &mut Context<'_, Self>) {
        self.listing_epoch = self.listing_epoch.wrapping_add(1);
        self.listings.clear();
        self.relist();
        self.list_folder(RelPath::root(), cx);
        let expanded: Vec<_> = self.expanded.iter().cloned().collect();
        for path in expanded {
            self.list_folder(path, cx);
        }
        cx.notify();
    }

    fn relist(&mut self) {
        self.rows = tree_rows(
            &self.listings,
            &self.expanded,
            Sorting {
                by: ExplorerSort::Name,
                facts: &HashMap::new(),
            },
        );
        self.list.reset(self.rows.len());
    }

    fn list_folder(&mut self, path: RelPath, cx: &mut Context<'_, Self>) {
        let Some(scope) = self.scope(cx) else { return };
        if matches!(
            self.listings.get(&path),
            Some(Listing::Loading | Listing::Listed(_))
        ) {
            return;
        }
        let _previous = self.listings.insert(path.clone(), Listing::Loading);
        self.relist();
        cx.notify();

        let client = self.page.client.clone();
        let request_scope = scope.clone();
        let request_path = path.clone();
        let task = self.page.runtime.spawn(async move {
            request_scope
                .workspace
                .directory
                .list(&client, request_scope.generation, &request_path)
                .await
        });
        let epoch = self.listing_epoch;
        cx.spawn(async move |this, cx| {
            let result = task.await.unwrap_or(Err(FilesError::Unavailable));
            let _gone = this.update(cx, |this, cx| {
                if this.listing_epoch != epoch || this.scope(cx).as_ref() != Some(&scope) {
                    return;
                }
                let listing = match result {
                    Ok(entries) => Listing::Listed(entries),
                    Err(error) => Listing::Failed(error.to_string()),
                };
                let _previous = this.listings.insert(path, listing);
                this.relist();
                cx.notify();
            });
        })
        .detach();
    }

    fn toggle_folder(&mut self, path: &RelPath, cx: &mut Context<'_, Self>) {
        if !self.expanded.remove(path) {
            let _new = self.expanded.insert(path.clone());
            self.list_folder(path.clone(), cx);
        }
        self.relist();
        cx.notify();
    }
}

fn connected(connection: &PaseoConnection) -> Option<PaseoGeneration> {
    match connection {
        PaseoConnection::Connected { generation, .. } => Some(*generation),
        PaseoConnection::Connecting | PaseoConnection::Disconnected { .. } => None,
    }
}

impl Render for FilesPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let tokens = vessel_app_kit::tokens(cx);
        let frame = div().size_full().min_h_0().min_w_0().flex().flex_col();
        if let Err(error) = &self.selection {
            return frame.child(note(error.to_string(), &tokens));
        }
        let Some(workspace) = self
            .workspace()
            .filter(|workspace| self.workspace_is_current(workspace, cx))
        else {
            return frame.child(note("Select a workspace to browse files.", &tokens));
        };
        let frame = frame.children(os_actions::feedback(self, &tokens, cx));
        if let Some(document) = self.documents.get(workspace) {
            return frame.child(document::render(self, document, &tokens, cx));
        }
        if self.generation.is_none() {
            return frame.child(note("Waiting for the workspace daemon.", &tokens));
        }
        frame.child(tree::render(self, &tokens, window, cx))
    }
}

fn note(text: impl Into<gpui::SharedString>, tokens: &Tokens) -> gpui::Div {
    use vessel_app_kit::{Type, TypeExt as _};

    div()
        .p(gpui::px(spacing::S3))
        .type_(Type::Body)
        .text_color(tokens.neutral.foreground_muted)
        .child(text.into())
}
