//! Sidebar clipboard reads use the same selected-connection lease as Explorer.
use crate::shell::Shell;
use vessel_app_kit::ui::{ClipboardItem, Context};
use vessel_app_link::{
    Command,
    workspace::code_source::{Answer, Body, Request},
};
use vessel_app_view::{
    Card, Machine,
    connection::ConnectionContext,
    toasts::ToastTone,
    workspace::{file_scope::FileScope, file_ticket::FileTickets},
};
use vessel_proto::workspace::WorkspaceRoot;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;

#[derive(Default)]
pub(super) struct CopyBranch {
    tickets: FileTickets,
    pending: Option<Request>,
}

impl CopyBranch {
    pub(super) fn cancel(&mut self) {
        self.pending = None;
    }
}

pub(super) fn scope(shell: &Shell, card: &Card) -> Option<FileScope> {
    // The stored branch describes placement at launch. Only the typed root
    // is needed to ask its node what is checked out now.
    let root = if let Some(worktree) = card.detail.worktree {
        WorkspaceRoot::Worktree { worktree }
    } else {
        WorkspaceRoot::Project {
            project: card.detail.project?,
        }
    };
    Some(FileScope::new(connection(shell, &card.machine)?, root))
}

fn connection(shell: &Shell, machine: &str) -> Option<ConnectionContext> {
    shell
        .fleet
        .machines
        .iter()
        .find(|item| item.name == machine)
        .and_then(Machine::connection_context)
}

fn still_selected(shell: &Shell, context: &ConnectionContext) -> bool {
    connection(shell, context.machine().as_str()).as_ref() == Some(context)
}

impl Shell {
    pub(super) fn copy_sidebar_branch(&mut self, scope: FileScope) {
        let selected = still_selected(self, scope.connection());
        let branch = &mut self.areas.sidebar.rows.branch;
        branch.cancel();
        if !selected {
            return;
        }
        if let Ok(ticket) = branch.tickets.issue() {
            let request = Request::Branch { scope, ticket };
            branch.pending = Some(request.clone());
            self.command(Command::CodeSource(request));
        }
    }

    pub(crate) fn workspace_source_answer(&mut self, answer: Answer, cx: &mut Context<'_, Self>) {
        if matches!(answer.request(), Request::Branch { .. }) {
            self.sidebar_branch_answer(answer, cx);
        } else if matches!(answer.request(), Request::FileWatch(_)) {
            self.file_watch_source_answer(answer, cx);
        } else if matches!(answer.request(), Request::HeaderStatus { .. }) {
            self.header_forge_answer(answer, cx);
        } else {
            self.code_source_answer(answer);
        }
    }

    fn sidebar_branch_answer(&mut self, answer: Answer, cx: &mut Context<'_, Self>) {
        let branch = &mut self.areas.sidebar.rows.branch;
        if branch.pending.as_ref() != Some(answer.request()) {
            return;
        }
        branch.cancel();
        if !still_selected(self, answer.request().context()) {
            return;
        }
        let live = answer.is_current();
        let (_, _, Body::Branch(result)) = answer.into_parts() else {
            return;
        };
        let words = self.t.lang.sidebar();
        if let (true, Ok(Some(name))) = (live, result) {
            cx.write_to_clipboard(ClipboardItem::new_string(name.to_string()));
            self.toast(words.branch_copied, ToastTone::Copied, cx);
        } else {
            self.toast(words.branch_unavailable, ToastTone::Info, cx);
        }
    }
}
