//! Changes for the workspace selected in the Paseo shell. Replace the read
//! and picker tasks on selection or connection changes. A branch click stays
//! bound to the original authenticated connection even if it disconnects.

mod commit;
mod render;

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Duration;

use gpui::{AnyView, App, AppContext as _, Context, Subscription, Task, Window};
use vessel_app_kit::{ComboboxState, VirtualList};
use vessel_app_link::paseo::changes::{
    Branch, ChangesClient, Checkout, Comparison, DiffSnapshot, FileBody, GitStatus, WorkspaceCwd,
};
use vessel_app_link::paseo::transport::{PaseoConnection, PaseoGeneration};
use vessel_app_view::Lang;
use vessel_app_view::workspace::changes::{ChangeRow, FileState, change_rows};
use vessel_proto::workspace::{FileChange, RelPath};

use super::{PageContext, Selection};

pub(super) fn mount(page: &PageContext, window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| Changes::new(page.clone(), window, cx)).into()
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Workspace {
    id: String,
    cwd: WorkspaceCwd,
}

impl Workspace {
    fn selected(selection: &Selection) -> Option<Self> {
        let id = selection.workspace_id.as_ref()?.clone();
        let cwd = WorkspaceCwd::new(selection.workspace_cwd.as_deref()?)?;
        Some(Self { id, cwd })
    }
}

enum View {
    Loading,
    Directory,
    Failed(String),
    Git {
        status: GitStatus,
        diff: Result<Rows, String>,
    },
}

struct Rows {
    files: Vec<FileChange>,
    bodies: HashMap<RelPath, FileState>,
    visible: Vec<ChangeRow>,
    omitted_paths: bool,
}

impl Rows {
    fn new(snapshot: DiffSnapshot, lang: Lang, folded: &HashSet<RelPath>) -> Self {
        let mut files = Vec::with_capacity(snapshot.files.len());
        let mut bodies = HashMap::with_capacity(snapshot.files.len());
        for file in snapshot.files {
            let body = match file.body {
                FileBody::Ready(body) => FileState::Read(body),
                FileBody::TooLarge => {
                    FileState::Failed(lang.workspace().labels().too_large.to_owned())
                }
            };
            let _before = bodies.insert(file.change.path.clone(), body);
            files.push(file.change);
        }
        let visible = change_rows(&files, folded, &bodies);
        Self {
            files,
            bodies,
            visible,
            omitted_paths: snapshot.omitted_paths,
        }
    }
}

enum BranchList {
    Waiting,
    Failed(String),
    Ready(Rc<Vec<Branch>>),
}

enum Read {
    Snapshot,
    Refresh,
    Switch(Branch),
}

struct Changes {
    page: PageContext,
    lang: Lang,
    workspace: Option<Workspace>,
    generation: Option<PaseoGeneration>,
    mode: Comparison,
    view: View,
    folded: HashSet<RelPath>,
    list: VirtualList,
    branch_picker: ComboboxState,
    comparison_picker: ComboboxState,
    branches: BranchList,
    read: Option<Task<()>>,
    suggestions: Option<Task<()>>,
    operation_error: Option<String>,
    commit: commit::State,
    _selection: Subscription,
    _connection: Task<()>,
}

impl Changes {
    fn new(page: PageContext, window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        let selection = cx.observe(&page.selection, |this, _, cx| this.rebind(cx));
        let mut connection = page.client.connection();
        let connected = generation(&connection.borrow_and_update());
        let watcher = cx.spawn(async move |this, cx| {
            while connection.changed().await.is_ok() {
                let next = generation(&connection.borrow_and_update());
                if this
                    .update(cx, |this, cx| this.connected(next, cx))
                    .is_err()
                {
                    break;
                }
            }
        });
        let lang = sys_locale::get_locale().map_or(Lang::En, |tag| Lang::from_tag(&tag));
        let mut panel = Self {
            page,
            lang,
            workspace: None,
            generation: connected,
            mode: Comparison::default(),
            view: View::Loading,
            folded: HashSet::new(),
            list: VirtualList::new(false),
            branch_picker: ComboboxState::with_query_change(Self::search_branches, window, cx),
            comparison_picker: ComboboxState::new(window, cx),
            branches: BranchList::Waiting,
            read: None,
            suggestions: None,
            operation_error: None,
            commit: commit::State::default(),
            _selection: selection,
            _connection: watcher,
        };
        panel.rebind(cx);
        panel
    }

    fn rebind(&mut self, cx: &mut Context<'_, Self>) {
        let workspace = Workspace::selected(self.page.selection.read(cx));
        if self.workspace != workspace {
            self.workspace = workspace;
            self.commit.close();
            self.mode = Comparison::default();
            self.folded.clear();
            self.restart(cx);
        }
    }

    fn connected(&mut self, generation: Option<PaseoGeneration>, cx: &mut Context<'_, Self>) {
        if self.generation != generation {
            self.generation = generation;
            self.restart(cx);
        }
    }

    fn restart(&mut self, cx: &mut Context<'_, Self>) {
        self.read = None;
        self.suggestions = None;
        self.branch_picker.close();
        self.comparison_picker.close();
        self.branches = BranchList::Waiting;
        self.operation_error = None;
        self.view = View::Loading;
        self.list.reset(0);
        self.load(Read::Snapshot, cx);
        cx.notify();
    }

    fn client(&self, cx: &App) -> Option<ChangesClient> {
        let workspace = self.workspace.as_ref()?;
        // The shared selection can already have changed when a callback from
        // its previous frame runs, even before this page receives the notice.
        if Workspace::selected(self.page.selection.read(cx)).as_ref() != Some(workspace) {
            return None;
        }
        Some(ChangesClient::new(
            self.page.client.clone(),
            self.generation?,
            workspace.cwd.clone(),
        ))
    }

    fn load(&mut self, action: Read, cx: &mut Context<'_, Self>) {
        if self.commit.is_pending() && !matches!(&action, Read::Snapshot) {
            return;
        }
        let Some(client) = self.client(cx).filter(|_| self.read.is_none()) else {
            return;
        };
        self.operation_error = None;
        let mode = self.mode;
        let request = self.page.runtime.spawn(async move {
            let operation = match action {
                Read::Snapshot => Ok(()),
                Read::Refresh => client.refresh().await,
                Read::Switch(branch) => client.switch(&branch).await,
            };
            let checkout = client.checkout(mode).await;
            (operation, checkout)
        });
        self.read = Some(cx.spawn(async move |this, cx| {
            let answer = request.await;
            let _updated = this.update(cx, |this, cx| {
                this.read = None;
                this.view = match answer {
                    Ok((operation, checkout)) => {
                        this.operation_error = operation.err().map(|error| error.to_string());
                        match checkout {
                            Ok(Checkout::Directory) => View::Directory,
                            Ok(Checkout::Git { status, diff }) => View::Git {
                                status,
                                diff: diff
                                    .map(|snapshot| Rows::new(snapshot, this.lang, &this.folded))
                                    .map_err(|error| error.to_string()),
                            },
                            Err(error) => View::Failed(error.to_string()),
                        }
                    }
                    Err(error) => View::Failed(error.to_string()),
                };
                let count = match &this.view {
                    View::Git { diff: Ok(rows), .. } => rows.visible.len(),
                    View::Loading
                    | View::Directory
                    | View::Failed(_)
                    | View::Git { diff: Err(_), .. } => 0,
                };
                this.list.reset(count);
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn comparison(&mut self, comparison: Comparison, cx: &mut Context<'_, Self>) {
        self.comparison_picker.close();
        if self.read.is_none()
            && !self.commit.is_pending()
            && self.mode != comparison
            && self.client(cx).is_some()
        {
            self.mode = comparison;
            self.folded.clear();
            self.view = View::Loading;
            self.list.reset(0);
            self.load(Read::Snapshot, cx);
        }
        cx.notify();
    }

    fn toggle_branches(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        if self.branch_picker.is_open() {
            self.branch_picker.close_and_restore(window, cx);
            self.suggestions = None;
        } else if self.read.is_none()
            && !self.commit.is_pending()
            && matches!(self.view, View::Git { .. })
        {
            self.comparison_picker.close();
            self.branch_picker
                .open(Some(self.lang.git_labels().filter), window, cx);
            self.search_branches(String::new(), cx);
        }
        cx.notify();
    }

    fn search_branches(&mut self, query: String, cx: &mut Context<'_, Self>) {
        let Some(client) = self.client(cx).filter(|_| self.branch_picker.is_open()) else {
            return;
        };
        self.branches = BranchList::Waiting;
        let runtime = self.page.runtime.clone();
        self.suggestions = Some(cx.spawn(async move |this, cx| {
            if !query.is_empty() {
                cx.background_executor()
                    .timer(Duration::from_millis(150))
                    .await;
            }
            let answer = runtime
                .spawn(async move { client.branches(query.trim()).await })
                .await;
            let _updated = this.update(cx, |this, cx| {
                this.branches = match answer {
                    Ok(Ok(branches)) => BranchList::Ready(Rc::new(branches)),
                    Ok(Err(error)) => BranchList::Failed(error.to_string()),
                    Err(error) => BranchList::Failed(error.to_string()),
                };
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn choose_branch(&mut self, shown: &Rc<Vec<Branch>>, index: usize, cx: &mut Context<'_, Self>) {
        let BranchList::Ready(current) = &self.branches else {
            return;
        };
        if !Rc::ptr_eq(shown, current) || !self.branch_picker.is_open() {
            return;
        }
        let Some(branch) = current.get(index).cloned() else {
            return;
        };
        self.branch_picker.close();
        if let View::Git { status, .. } = &self.view
            && status.branch() != Some(&branch)
        {
            self.commit.close();
            self.load(Read::Switch(branch), cx);
        }
        cx.notify();
    }

    fn fold(&mut self, path: &RelPath, cx: &mut Context<'_, Self>) {
        let View::Git { diff: Ok(rows), .. } = &mut self.view else {
            return;
        };
        if !self.folded.remove(path) {
            let _inserted = self.folded.insert(path.clone());
        }
        rows.visible = change_rows(&rows.files, &self.folded, &rows.bodies);
        self.list.reset(rows.visible.len());
        cx.notify();
    }
}

fn generation(connection: &PaseoConnection) -> Option<PaseoGeneration> {
    match connection {
        PaseoConnection::Connected { generation, .. } => Some(*generation),
        PaseoConnection::Connecting | PaseoConnection::Disconnected { .. } => None,
    }
}
