//! The Files tab: Paseo's files panel in the Explorer. The session's
//! folder as a tree (a folder read when first opened, 12 per level, the
//! folder or file glyph, what git ignores dimmed), and a file chosen shown
//! in the panel with its lines numbered and coloured by the page's lexer,
//! Back to the tree.

use vessel_app_kit::ui::{
    AnyElement, Context, IntoElement as _, ParentElement as _, Styled as _, Window, div, px,
};
use vessel_app_kit::{Tokens, VirtualList};
use vessel_app_view::workspace::file_scope::FileScope;
use vessel_app_view::workspace::file_ticket::FileTicket;
use vessel_app_view::workspace::file_tree::Listing;
use vessel_app_view::workspace::problem::Problem;
use vessel_app_view::workspace::syntax::{language_of, line_states};
use vessel_app_view::workspace::watch::{ReadAnchor, Watch};
use vessel_proto::ErrorCode;
use vessel_proto::workspace::{
    DirListing, FileContent, FileRead, ListDir, ReadFile, RelPath, WorkspaceRoot,
};

use super::{CodePanel, Shown, Tab, Viewer, document::Document};
use crate::shell::Shell;
use vessel_app_link::{
    Command,
    workspace::{Ask, FileAsk, code_source::Request},
};

mod refresh;

impl CodePanel {
    pub(super) fn scoped_root_origin(&self) -> Option<(FileScope, FileTicket)> {
        let (_, root) = self.root()?;
        let origin = self
            .target
            .as_ref()?
            .receipt
            .as_ref()
            .filter(|origin| origin.current())?;
        Some((FileScope::new(origin.context.clone(), *root), origin.ticket))
    }
}

impl Shell {
    /// List `dir`, unless it is listed or being listed.
    pub(super) fn read_folder(&mut self, dir: &RelPath) {
        let panel = &mut self.areas.workspace.code;
        let Some((machine, root)) = panel
            .root()
            .map(|(machine, root)| (machine.to_owned(), *root))
        else {
            return;
        };
        if (dir.is_root() && panel.files.actions.root_retry.is_some())
            || matches!(
                panel.files.listings.get(dir),
                Some(Listing::Listed(_) | Listing::Loading)
            )
        {
            return;
        }
        let _was = panel.files.listings.insert(dir.clone(), Listing::Loading);
        panel.files.relist();
        self.ask(
            &machine,
            Ask::File(FileAsk::List(ListDir {
                root,
                dir: dir.clone(),
                ignored: true,
            })),
        );
    }

    pub(super) fn retry_root_folder(
        &mut self,
        scope: &FileScope,
        root_ticket: FileTicket,
        cx: &mut Context<'_, Self>,
    ) {
        let panel = &mut self.areas.workspace.code;
        let dir = RelPath::root();
        let Some((current_scope, current_ticket)) = panel.scoped_root_origin() else {
            return;
        };
        if !panel.open
            || panel.tab != Tab::Files
            || panel.files.viewer.is_some()
            || !matches!(panel.files.listings.get(&dir), Some(Listing::Failed(_)))
            || scope != &current_scope
            || root_ticket != current_ticket
        {
            return;
        }
        let Ok(ticket) = panel.tickets.issue() else {
            return;
        };
        let request = Request::FolderRetry {
            scope: current_scope,
            root_ticket,
            ticket,
        };
        panel.files.actions.root_retry = Some(request.clone());
        let _before = panel.files.listings.insert(dir, Listing::Loading);
        panel.files.relist();
        self.command(Command::CodeSource(request));
        cx.notify();
    }

    pub(super) fn folder_retry_answer(
        &mut self,
        request: &Request,
        result: Result<DirListing, Problem>,
    ) {
        let Request::FolderRetry {
            scope, root_ticket, ..
        } = request
        else {
            return;
        };
        let panel = &mut self.areas.workspace.code;
        if panel.files.actions.root_retry.as_ref() != Some(request) {
            return;
        }
        panel.files.actions.root_retry = None;
        let same = panel
            .target
            .as_ref()
            .and_then(|target| target.receipt.as_ref())
            .is_some_and(|origin| {
                origin.ticket == *root_ticket && &origin.context == scope.connection()
            });
        if same {
            self.folder_read(
                &ListDir {
                    root: scope.root(),
                    dir: RelPath::root(),
                    ignored: true,
                },
                result,
            );
        }
    }

    pub(super) fn toggle_folder(&mut self, path: &RelPath, cx: &mut Context<'_, Self>) {
        let files = &mut self.areas.workspace.code.files;
        if !files.open.remove(path) {
            let _new = files.open.insert(path.clone());
            self.read_folder(path);
        }
        self.areas.workspace.code.files.relist();
        cx.notify();
    }

    pub(super) fn open_file(&mut self, path: RelPath, cx: &mut Context<'_, Self>) {
        self.open_file_at(path, None, cx);
    }

    /// Show `path` from an answer (a file just made), with no frame to
    /// notify: the answer's own handling repaints.
    pub(super) fn open_file_at_quietly(&mut self, path: RelPath) {
        let panel = &mut self.areas.workspace.code;
        if panel.files.viewer.is_some() {
            return;
        }
        let Some((machine, root)) = panel
            .root()
            .map(|(machine, root)| (machine.to_owned(), *root))
        else {
            return;
        };
        self.show_file(&machine, root, path, None);
    }

    /// Show `path`, at line `line` (from 1) when given.
    pub(super) fn open_file_at(
        &mut self,
        path: RelPath,
        line: Option<u32>,
        cx: &mut Context<'_, Self>,
    ) {
        let panel = &mut self.areas.workspace.code;
        let Some((machine, root)) = panel
            .root()
            .map(|(machine, root)| (machine.to_owned(), *root))
        else {
            return;
        };
        if let Some(viewer) = panel.files.viewer.as_mut() {
            if viewer.path == path {
                if let Some(line) = line {
                    viewer.requested_line = Some(line);
                    viewer.look.side = vessel_app_view::workspace::viewers::Side::opening(true);
                    if viewer.edit.is_some() || matches!(viewer.text, Shown::Loading) {
                        viewer.goto = Some(line);
                    } else {
                        super::search::reveal_line(&viewer.list, line);
                    }
                }
                cx.notify();
                return;
            }
            if !viewer.replaceable(cx) {
                return;
            }
        }
        self.show_file(&machine, root, path, line);
        cx.notify();
    }

    /// Desktop Source reads up to 1 MiB in one page. Phones are read-only.
    fn show_file(&mut self, machine: &str, root: WorkspaceRoot, path: RelPath, line: Option<u32>) {
        let known = self
            .fleet
            .machines
            .iter()
            .find(|known| known.name == machine);
        let protocol = known.and_then(|known| known.protocol);
        let opened_on = known.and_then(vessel_app_view::Machine::connection_context);
        let look = super::panels::Look::of(
            &path,
            line.is_some(),
            vessel_app_view::workspace::file_panels::offered(protocol),
        );
        let panel = &mut self.areas.workspace.code;
        let scope = panel.file_scope(root);
        let Ok(instance) = panel.tickets.issue() else {
            return;
        };
        let files = &mut panel.files;
        // An image drawn by its panel is not edited; its first page tells
        // the watch its version.
        let editable = scope.is_some() && !files.narrow.get() && look.image.is_none();
        files.viewer = Some(Viewer {
            path: path.clone(),
            document: Document::new(instance, scope),
            text: Shown::Loading,
            list: VirtualList::new(false),
            requested_line: line,
            opened_on,
            goto: line,
            chosen: None,
            edit: editable.then(super::editing::Editing::new),
            watch: Watch::default(),
            look,
        });
        let read = if editable {
            super::editing::whole_read(root, path)
        } else {
            ReadFile {
                root,
                path,
                offset: 0,
                limit: None,
            }
        };
        self.send_document_read(machine, read);
    }

    pub(super) fn send_document_read(&mut self, machine: &str, ask: ReadFile) {
        let Some(viewer) = self.areas.workspace.code.files.viewer.as_mut() else {
            return;
        };
        // Every legacy reply identifies a path. Keep the opening in place
        // until outstanding reads have drained, so reopen cannot take them.
        viewer.document.reads = viewer.document.reads.saturating_add(1);
        self.ask(machine, Ask::File(FileAsk::Read(ask)));
    }

    /// Install the read before updating the watch and image's revision.
    /// Only an explicit missing reply can anchor a watch on absence.
    pub(in crate::areas::workspace) fn file_read_answered(
        &mut self,
        ask: &ReadFile,
        result: Result<FileRead, Problem>,
        cx: &mut Context<'_, Self>,
    ) {
        let panel = &self.areas.workspace.code;
        if panel.root().map(|(_, root)| root) != Some(&ask.root)
            || !panel
                .files
                .viewer
                .as_ref()
                .is_some_and(|viewer| viewer.path == ask.path && viewer.document.reads != 0)
            || self.ignore_retired_file_read()
        {
            return;
        }
        let version = result.as_ref().ok().map(|read| read.version.clone());
        let seen = if result
            .as_ref()
            .is_err_and(|problem| problem.code() == Some(ErrorCode::NotFound))
        {
            ReadAnchor::Missing
        } else {
            version
                .as_ref()
                .and_then(|version| version.hash.clone())
                .map_or(ReadAnchor::Unknown, ReadAnchor::Hashed)
        };
        self.file_read(ask, result, cx);
        self.code_file_seen(ask, seen);
        self.code_image_seen(ask, version);
    }

    /// A file's first page arrived.
    pub(super) fn file_read(
        &mut self,
        ask: &ReadFile,
        result: Result<FileRead, Problem>,
        cx: &mut Context<'_, Self>,
    ) {
        let words = self.words();
        let panel = &mut self.areas.workspace.code;
        let Some(viewer) = panel.files.viewer.as_mut() else {
            return;
        };
        viewer.document.reads = viewer.document.reads.saturating_sub(1);
        let edited = viewer.edit.is_some();
        if edited {
            if self.editing_read(&result, cx) {
                return;
            }
            // Not editable (binary, or more than a page): shown read-only.
            if let Some(viewer) = self.areas.workspace.code.files.viewer.as_mut() {
                viewer.edit = None;
            }
        }
        let panel = &mut self.areas.workspace.code;
        let Some(viewer) = panel
            .files
            .viewer
            .as_mut()
            .filter(|viewer| viewer.path == ask.path)
        else {
            return;
        };
        viewer.text = match result {
            Ok(read) => match read.content {
                FileContent::Text { text, next, .. } => {
                    let lines: Vec<String> = text.lines().map(str::to_owned).collect();
                    let language = language_of(ask.path.as_str());
                    let states = line_states(lines.iter().map(String::as_str), language);
                    Shown::Text {
                        lines,
                        states,
                        more: next.is_some(),
                    }
                }
                FileContent::Binary | FileContent::Unknown => Shown::Binary,
            },
            // The sentence is the panel's (`labels.read_failed`); the
            // node's reason is shown under it.
            Err(problem) => Shown::Failed(words.problem(&problem)),
        };
        viewer.look.text_read();
        let rows = match &viewer.text {
            Shown::Text { lines, more, .. } => lines.len().saturating_add(usize::from(*more)),
            Shown::Loading | Shown::Binary | Shown::Failed(_) => 0,
        };
        viewer.list.reset(rows);
        if let Some(line) = viewer.goto.take() {
            super::search::reveal_line(&viewer.list, line);
        }
    }
}

/// The tab: the file shown, else the tree.
pub(super) fn render(
    shell: &Shell,
    tokens: &Tokens,
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    let files = &shell.areas.workspace.code.files;
    files.narrow.set(vessel_app_kit::breakpoint::phone(window));
    if let Some(viewer) = &files.viewer {
        return super::viewer::viewer_element(shell, viewer, tokens, window, cx);
    }
    let found = super::found::results(shell, tokens, cx);
    // Paseo's sort trigger orders the tree: none over search results.
    let sort = if found.is_none() {
        super::sort::trigger(shell, tokens, cx)
    } else {
        None
    };
    let body = found.unwrap_or_else(|| {
        files
            .list
            .element(
                cx.processor(|shell: &mut Shell, index: usize, _window, cx| {
                    let tokens = vessel_app_kit::tokens(cx);
                    super::tree::tree_row(shell, index, &tokens, cx)
                }),
            )
            .into_any_element()
    });
    div()
        .flex_1()
        .min_h(px(0.0))
        .flex()
        .flex_col()
        .child(super::search::bar(shell, tokens, sort, cx))
        .children(super::actions_view::refused_note(shell, tokens))
        .child(div().flex_1().min_h(px(0.0)).child(body))
        .children(super::actions_view::overlays(shell, tokens, window, cx))
        .into_any_element()
}
