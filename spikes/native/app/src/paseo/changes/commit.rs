//! Commit drafts belong to the selected host's workspace. The mutation owns
//! its acknowledgement independently of the page's replaceable read task.

use std::collections::HashMap;
use std::rc::Rc;

use gpui::{App, Context, Task, Window};
use vessel_app_kit::{Editability, SendOn, TextField};
use vessel_app_link::paseo::changes::{ChangesClient, ChangesError, CommitScope, GitStatus};
use vessel_app_link::paseo::transport::PaseoError;
use vessel_proto::workspace::CommitMessage;

use super::{Changes, Read, View, Workspace};

mod draw;

#[derive(Default)]
pub(super) struct State {
    open: Option<Rc<Workspace>>,
    drafts: HashMap<Workspace, Draft>,
    pending: Option<Pending>,
    committed: Option<Workspace>,
}

struct Draft {
    field: TextField,
    issue: Option<Failure>,
}

struct Failure {
    scope: CommitScope,
    issue: Issue,
}

struct Pending {
    workspace: Workspace,
    _task: Task<()>,
}

enum Issue {
    Refused(String),
    Unknown(String),
}

impl Issue {
    fn from_error(error: &ChangesError) -> Self {
        let detail = error.to_string();
        if matches!(
            error,
            ChangesError::Transport(
                PaseoError::OutcomeUnknown | PaseoError::RequestTimeout | PaseoError::Protocol
            ) | ChangesError::Protocol(_)
                | ChangesError::WrongCheckout
                | ChangesError::Unsuccessful
        ) {
            Self::Unknown(detail)
        } else {
            Self::Refused(detail)
        }
    }
}

impl State {
    pub(super) fn close(&mut self) {
        self.open = None;
    }

    pub(super) const fn is_pending(&self) -> bool {
        self.pending.is_some()
    }

    fn pending_for(&self, workspace: &Workspace) -> bool {
        self.pending
            .as_ref()
            .is_some_and(|pending| &pending.workspace == workspace)
    }

    fn can_open(&self, workspace: &Workspace, status: &GitStatus) -> bool {
        self.open.is_none() && (status.has_changes() || self.drafts.contains_key(workspace))
    }
}

impl Changes {
    fn open_commit(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let (Some(workspace), View::Git { status, .. }) = (self.workspace.as_ref(), &self.view)
        else {
            return;
        };
        if self.read.is_some()
            || self.commit.is_pending()
            || !self.commit.can_open(workspace, status)
            || self.client(cx).is_none()
        {
            return;
        }

        self.branch_picker.close();
        self.comparison_picker.close();
        let hint = self.lang.git_labels().message_hint;
        let draft = self
            .commit
            .drafts
            .entry(workspace.clone())
            .or_insert_with(|| {
                let field = TextField::form_multiline(
                    hint,
                    |_changes: &mut Self, _message, _window, _cx| {},
                    window,
                    cx,
                );
                field.set_send_on(SendOn::ButtonOnly);
                Draft { field, issue: None }
            });
        self.commit.open = Some(Rc::new(workspace.clone()));
        self.commit.committed = None;
        draft.field.focus(window, cx);
        cx.notify();
    }

    fn close_commit(&mut self, shown: &Rc<Workspace>, cx: &mut Context<'_, Self>) {
        if self
            .commit
            .open
            .as_ref()
            .is_some_and(|open| Rc::ptr_eq(open, shown))
            && !self.commit.pending_for(shown)
        {
            self.commit.close();
            cx.notify();
        }
    }

    fn submit_commit(
        &mut self,
        shown: &Rc<Workspace>,
        scope: CommitScope,
        cx: &mut Context<'_, Self>,
    ) {
        if !self
            .commit
            .open
            .as_ref()
            .is_some_and(|open| Rc::ptr_eq(open, shown))
            || self.workspace.as_ref() != Some(shown.as_ref())
        {
            return;
        }
        let Some(client) = self.commit_client(cx) else {
            return;
        };
        let Some(draft) = self.commit.drafts.get_mut(shown.as_ref()) else {
            return;
        };
        let Ok(message) = draft.field.text(cx).trim().parse::<CommitMessage>() else {
            return;
        };

        draft.issue = None;
        draft.field.set_editability(Editability::ReadOnly, cx);
        let request = self
            .page
            .runtime
            .spawn(async move { client.commit(&message, scope).await });
        let workspace = shown.as_ref().clone();
        let target = workspace.clone();
        let task = cx.spawn(async move |this, cx| {
            let answer = match request.await {
                Ok(result) => result.map_err(|error| Issue::from_error(&error)),
                Err(error) => Err(Issue::Unknown(error.to_string())),
            };
            let _updated = this.update(cx, |this, cx| {
                this.commit_finished(&target, scope, answer, cx);
            });
        });
        self.commit.pending = Some(Pending {
            workspace,
            _task: task,
        });
        cx.notify();
    }

    fn commit_finished(
        &mut self,
        workspace: &Workspace,
        scope: CommitScope,
        answer: Result<(), Issue>,
        cx: &mut Context<'_, Self>,
    ) {
        self.commit.pending = None;
        let reread = if answer.is_err() && scope == CommitScope::All {
            // A failed all-changes commit can stage paths before Git refuses
            // the commit. The daemon's cached status may predate that staging.
            Read::Refresh
        } else {
            Read::Snapshot
        };
        match answer {
            Ok(()) => {
                drop(self.commit.drafts.remove(workspace));
                if self.commit.open.as_deref() == Some(workspace) {
                    self.commit.close();
                }
                self.commit.committed = Some(workspace.clone());
            }
            Err(issue) => {
                if let Some(draft) = self.commit.drafts.get_mut(workspace) {
                    draft.issue = Some(Failure { scope, issue });
                    draft.field.set_editability(Editability::Editable, cx);
                }
            }
        }
        if Workspace::selected(self.page.selection.read(cx)).as_ref() == Some(workspace)
            && self.workspace.as_ref() == Some(workspace)
        {
            self.read = None;
            self.load(reread, cx);
        }
        cx.notify();
    }

    fn commit_client(&self, cx: &App) -> Option<ChangesClient> {
        self.client(cx).filter(|_| {
            self.read.is_none()
                && !self.commit.is_pending()
                && matches!(&self.view, View::Git { status, .. } if status.has_changes())
        })
    }
}
