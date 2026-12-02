//! Recent commits for the existing Changes comparison picker.
//!
//! Pin the picker to its original checkout and opening because a delayed
//! history reply or a retained row must not pick a commit in a new checkout.
//! Only the selected commit ID enters the existing summary and diff owner.

use std::rc::Rc;

use vessel_app_kit::ui::{AnyElement, Context, SharedString, Window};
use vessel_app_kit::{ComboHandlers, ComboHeader, ComboRow, Side, Tokens, combobox};
use vessel_app_link::{Command, DeliveryGuard, workspace::code_source::Request};
use vessel_app_view::workspace::{file_scope::FileScope, problem::Problem};
use vessel_proto::workspace::{CommitId, CommitPage, DiffScope, ReadLog, WorkspaceRoot};

use super::{ScopeKind, Shell, shown_source::RootReceipt};

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;

const RECENT_COMMITS: u32 = 20;

#[derive(Default)]
pub(super) struct History {
    request: Option<Request>,
    result: Option<Result<(DeliveryGuard, CommitPage), Problem>>,
}

impl Shell {
    pub(super) fn toggle_comparison_picker(
        &mut self,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let changes = &mut self.areas.workspace.code.changes;
        if changes.picker.is_open() {
            changes.close_changes_menus();
        } else {
            changes.path_menu.close();
            changes.picker.open(None, window, cx);
            self.read_history();
        }
        cx.notify();
    }

    fn history_checkout(&self) -> Option<(&RootReceipt, WorkspaceRoot)> {
        let (machine, root) = self.code_git_context()?;
        let open = self.areas.session.open.as_ref()?;
        let receipt = self
            .areas
            .workspace
            .code
            .target
            .as_ref()?
            .receipt
            .as_ref()?;
        (self.route == crate::routes::Route::Session
            && open.machine == machine
            && open.session == receipt.session
            && receipt.context.machine().as_str() == machine
            && receipt.current())
        .then_some((receipt, *root))
    }

    fn read_history(&mut self) {
        let changes = &mut self.areas.workspace.code.changes;
        changes.history = History::default();
        let Some((receipt, root)) = self.history_checkout() else {
            return;
        };
        let scope = FileScope::new(receipt.context.clone(), root);
        let root_ticket = receipt.ticket;
        let panel = &mut self.areas.workspace.code;
        let Ok(ticket) = panel.tickets.issue() else {
            return;
        };
        let request = Request::History {
            scope,
            root_ticket,
            ticket,
            ask: ReadLog {
                root,
                from: None,
                skip: 0,
                limit: Some(RECENT_COMMITS),
            },
        };
        panel.changes.history.request = Some(request.clone());
        self.command(Command::CodeSource(request));
    }

    fn history_request_is_current(&self, request: &Request) -> bool {
        let changes = &self.areas.workspace.code.changes;
        if !changes.picker.is_open() || changes.history.request.as_ref() != Some(request) {
            return false;
        }
        let Request::History {
            scope, root_ticket, ..
        } = request
        else {
            return false;
        };
        self.history_checkout().is_some_and(|(receipt, root)| {
            *root_ticket == receipt.ticket
                && scope.root() == root
                && scope.connection() == &receipt.context
        })
    }

    pub(super) fn commit_history_answer(
        &mut self,
        request: &Request,
        guard: Option<DeliveryGuard>,
        result: Result<CommitPage, Problem>,
    ) {
        if !self.history_request_is_current(request) {
            return;
        }
        self.areas.workspace.code.changes.history.result = Some(result.and_then(|page| {
            guard
                .filter(|guard| guard.validate(request.context()).is_ok())
                .map(|guard| (guard, page))
                .ok_or_else(|| Problem::Gone(String::new()))
        }));
    }

    fn choose_history_commit(
        &mut self,
        request: &Request,
        id: &CommitId,
        cx: &mut Context<'_, Self>,
    ) {
        if !self.history_request_is_current(request) {
            return;
        }
        let history = &self.areas.workspace.code.changes.history;
        if let Some(Ok((guard, page))) = &history.result
            && guard.validate(request.context()).is_ok()
            && page.commits.iter().any(|commit| &commit.id == id)
        {
            self.choose_scope(DiffScope::Commit { id: id.clone() }, cx);
        }
    }
}

/// Render the ordinary comparisons and the recent commits of the admitted checkout.
pub(super) fn picker(
    shell: &Shell,
    tokens: &Tokens,
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    let changes = &shell.areas.workspace.code.changes;
    if !changes.picker.is_open() {
        return None;
    }
    let words = shell.words();
    let mut rows: Vec<ComboRow> = ScopeKind::ALL
        .into_iter()
        .map(|kind| {
            let mut row = ComboRow::new(words.scope_label(&kind.scope()));
            row.detail = Some(words.scope_detail(kind).into());
            row.checked = kind.scope() == changes.scope;
            row
        })
        .collect();
    let history = append_history_rows(shell, &mut rows);
    let header = ComboHeader {
        title: None,
        back: false,
        search: false,
        empty: SharedString::default(),
        note: None,
        side: Side::Below,
    };
    let handlers = ComboHandlers {
        state: |shell: &mut Shell| &mut shell.areas.workspace.code.changes.picker,
        chose: Rc::new(
            move |shell: &mut Shell, index, _window: &mut Window, cx: &mut Context<'_, Shell>| {
                if let Some(kind) = ScopeKind::ALL.get(index) {
                    shell.choose_scope(kind.scope(), cx);
                } else if let Some((request, ids)) = &history
                    && let Some(id) = index
                        .checked_sub(ScopeKind::ALL.len())
                        .and_then(|at| ids.get(at))
                {
                    shell.choose_history_commit(request, id, cx);
                }
            },
        ),
        back: None,
    };
    combobox(
        "code-scope-list",
        &changes.picker,
        &header,
        &rows,
        &handlers,
        300.0,
        tokens,
        window,
        cx,
    )
}

fn append_history_rows(
    shell: &Shell,
    rows: &mut Vec<ComboRow>,
) -> Option<(Request, Vec<CommitId>)> {
    let changes = &shell.areas.workspace.code.changes;
    let history = &changes.history;
    let request = history
        .request
        .as_ref()
        .filter(|request| shell.history_request_is_current(request))?;
    let words = shell.words();
    let labels = words.labels();
    let start = rows.len();
    let mut ids = Vec::new();
    match &history.result {
        Some(Ok((guard, page))) if guard.validate(request.context()).is_ok() => {
            for commit in &page.commits {
                let scope = DiffScope::Commit {
                    id: commit.id.clone(),
                };
                let label = words.scope_label(&scope);
                let mut row = if commit.subject.is_empty() {
                    ComboRow::new(label)
                } else {
                    let mut row = ComboRow::new(commit.subject.clone());
                    row.detail = Some(label.into());
                    row
                };
                row.checked = changes.scope == scope;
                rows.push(row);
                ids.push(commit.id.clone());
            }
            if ids.is_empty() {
                rows.push(message(labels.no_recent_commits));
            }
        }
        Some(Err(problem)) => rows.push(message(words.problem(problem))),
        Some(Ok(_)) => return None,
        None => rows.push(message(labels.loading)),
    }
    if let Some(row) = rows.get_mut(start) {
        row.heading = Some(labels.recent_commits.into());
    }
    Some((request.clone(), ids))
}

fn message(label: impl Into<SharedString>) -> ComboRow {
    let mut row = ComboRow::new(label);
    row.disabled = true;
    row
}
