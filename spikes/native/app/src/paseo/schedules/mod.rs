//! The Paseo Schedules page owns reads, edits and pending receipts for the
//! host selected by the shell. Work from an old connection cannot update it.
use std::sync::Arc;

use gpui::{AnyView, App, AppContext as _, Context, Task, Window};
use vessel_app_link::paseo::{
    schedules::{Create, Run, ScheduleClient, ScheduleError, ScheduleId, Status, Summary, Update},
    transport::{PaseoConnection, PaseoGeneration},
};

use super::PageContext;

mod draw;
mod form;

pub(super) fn mount(page: &PageContext, _window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| Schedules::new(page.clone(), cx)).into()
}

struct Schedules {
    page: PageContext,
    generation: Option<PaseoGeneration>,
    host: Option<Arc<str>>,
    rows: Vec<Summary>,
    detail: Option<Detail>,
    form: Option<form::Editor>,
    pending: Option<Pending>,
    connection_error: Option<String>,
    error: Option<String>,
    unconfirmed: bool,
    _connection_watch: Task<()>,
}

struct Detail {
    summary: Summary,
    runs: Vec<Run>,
    show_history: bool,
    run: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pending {
    Read,
    Write,
}

enum Action {
    List,
    Reconcile,
    Inspect(ScheduleId),
    Logs(ScheduleId),
    Create(Create),
    Update(ScheduleId, Update),
    Pause(ScheduleId),
    Resume(ScheduleId),
}

enum Reply {
    Listed(Vec<Summary>),
    Reconciled(Vec<Summary>),
    Inspected(Summary, Vec<Run>),
    History(Vec<Run>),
    Saved(Summary),
    Status(Summary),
}

impl Schedules {
    fn new(page: PageContext, cx: &mut Context<'_, Self>) -> Self {
        let mut connection = page.client.connection();
        let task = cx.spawn(async move |this, cx| {
            loop {
                let observed = connection.borrow_and_update().clone();
                if this
                    .update(cx, |view, cx| view.connection_changed(observed, cx))
                    .is_err()
                    || connection.changed().await.is_err()
                {
                    break;
                }
            }
        });
        Self {
            page,
            generation: None,
            host: None,
            rows: Vec::new(),
            detail: None,
            form: None,
            pending: None,
            connection_error: None,
            error: None,
            unconfirmed: false,
            _connection_watch: task,
        }
    }

    fn connection_changed(&mut self, state: PaseoConnection, cx: &mut Context<'_, Self>) {
        let connected = match state {
            PaseoConnection::Connected { generation, server } => {
                if self.generation == Some(generation) {
                    return;
                }
                self.host = Some(Arc::from(if server.hostname.is_empty() {
                    server.server_id.as_str()
                } else {
                    server.hostname.as_str()
                }));
                self.generation = Some(generation);
                self.connection_error = None;
                true
            }
            PaseoConnection::Connecting => {
                self.generation = None;
                self.connection_error = None;
                false
            }
            PaseoConnection::Disconnected { error, .. } => {
                self.generation = None;
                self.connection_error = Some(error.to_string());
                false
            }
        };
        // A reconnect reads a fresh list. A lost write can have committed, so
        // clear its controls and ask the user to reconcile against that list.
        self.unconfirmed |= self.pending == Some(Pending::Write);
        self.pending = None;
        self.error = None;
        self.rows.clear();
        self.detail = None;
        self.form = None;
        if connected {
            self.start(Action::List, cx);
        }
        cx.notify();
    }

    fn is_current(&self, generation: PaseoGeneration) -> bool {
        self.generation == Some(generation)
            && matches!(
                *self.page.client.connection().borrow(),
                PaseoConnection::Connected { generation: live, .. } if live == generation
            )
    }

    fn start(&mut self, action: Action, cx: &mut Context<'_, Self>) {
        let Some(generation) = self
            .generation
            .filter(|generation| self.is_current(*generation))
        else {
            return;
        };
        if self.pending.is_some() || (self.unconfirmed && action.pending() == Pending::Write) {
            return;
        }
        let pending = action.pending();
        self.pending = Some(pending);
        if pending == Pending::Write
            && let Some(form) = &self.form
        {
            form.hold(true, cx);
        }
        self.error = None;
        let client = ScheduleClient::new(self.page.client.clone(), generation);
        let worker = self.page.runtime.spawn(action.execute(client));
        cx.spawn(async move |this, cx| {
            let result = worker.await;
            let _closed = this.update(cx, |view, cx| {
                if view.is_current(generation) {
                    view.finish(result, pending, cx);
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn finish(
        &mut self,
        result: Result<Result<Reply, ScheduleError>, tokio::task::JoinError>,
        pending: Pending,
        cx: &mut Context<'_, Self>,
    ) {
        self.pending = None;
        if let Some(form) = &self.form {
            form.hold(false, cx);
        }
        match result {
            Ok(Ok(reply)) => self.apply(reply),
            Ok(Err(error)) => {
                self.unconfirmed |= pending == Pending::Write && error.outcome_unknown();
                self.error = Some(error.to_string());
            }
            Err(_) => {
                self.unconfirmed |= pending == Pending::Write;
                self.error = Some("The schedule request was interrupted.".into());
            }
        }
        cx.notify();
    }

    fn apply(&mut self, reply: Reply) {
        match reply {
            Reply::Reconciled(rows) => {
                self.unconfirmed = false;
                self.rows = rows;
                self.sort_rows();
            }
            Reply::Listed(rows) => {
                self.rows = rows;
                self.sort_rows();
            }
            Reply::Inspected(summary, runs) => {
                let show_history = self
                    .detail
                    .as_ref()
                    .is_some_and(|detail| detail.show_history);
                self.record(summary.clone());
                self.detail = Some(Detail {
                    summary,
                    runs,
                    show_history,
                    run: None,
                });
            }
            Reply::History(runs) => {
                if let Some(detail) = &mut self.detail {
                    detail.runs = runs;
                    detail.show_history = true;
                    detail.run = None;
                }
            }
            Reply::Saved(summary) => {
                self.form = None;
                self.record(summary.clone());
                if let Some(detail) = &mut self.detail {
                    detail.summary = summary;
                } else {
                    self.detail = Some(Detail {
                        summary,
                        runs: Vec::new(),
                        show_history: false,
                        run: None,
                    });
                }
            }
            Reply::Status(summary) => {
                self.record(summary.clone());
                if let Some(detail) = &mut self.detail {
                    detail.summary = summary;
                }
            }
        }
    }

    fn sort_rows(&mut self) {
        self.rows.sort_by(|left, right| {
            right
                .created_at
                .cmp(&left.created_at)
                .then_with(|| left.id.as_str().cmp(right.id.as_str()))
        });
    }

    fn record(&mut self, summary: Summary) {
        if let Some(row) = self.rows.iter_mut().find(|row| row.id == summary.id) {
            *row = summary;
        } else {
            self.rows.push(summary);
        }
        self.sort_rows();
    }

    fn refresh(&mut self, cx: &mut Context<'_, Self>) {
        match &self.detail {
            Some(detail) => self.start(Action::Inspect(detail.summary.id.clone()), cx),
            None => self.start(Action::List, cx),
        }
    }

    fn change_status(&mut self, cx: &mut Context<'_, Self>) {
        if let Some(detail) = &self.detail {
            let id = detail.summary.id.clone();
            match detail.summary.status {
                Status::Active => self.start(Action::Pause(id), cx),
                Status::Paused => self.start(Action::Resume(id), cx),
                Status::Completed => {}
            }
        }
    }

    fn history(&mut self, cx: &mut Context<'_, Self>) {
        if let Some(detail) = &self.detail {
            self.start(Action::Logs(detail.summary.id.clone()), cx);
        }
    }
}

impl Action {
    fn pending(&self) -> Pending {
        match self {
            Self::List | Self::Reconcile | Self::Inspect(_) | Self::Logs(_) => Pending::Read,
            Self::Create(_) | Self::Update(..) | Self::Pause(_) | Self::Resume(_) => Pending::Write,
        }
    }

    async fn execute(self, client: ScheduleClient) -> Result<Reply, ScheduleError> {
        match self {
            Self::List => client.list().await.map(Reply::Listed),
            Self::Reconcile => client.list().await.map(Reply::Reconciled),
            Self::Inspect(id) => client
                .inspect(&id)
                .await
                .map(|(summary, runs)| Reply::Inspected(summary, runs)),
            Self::Logs(id) => client.logs(&id).await.map(Reply::History),
            Self::Create(definition) => client.create(&definition).await.map(Reply::Saved),
            Self::Update(id, patch) => client.update(&id, &patch).await.map(Reply::Saved),
            Self::Pause(id) => client.pause(&id).await.map(Reply::Status),
            Self::Resume(id) => client.resume(&id).await.map(Reply::Status),
        }
    }
}
