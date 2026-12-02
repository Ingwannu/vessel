//! Ordinary plugin gallery, trust confirmation and installed detail. Every
//! command is scoped to the host generation that displayed the choice.

mod draw;
mod effects;

use gpui::{Context, Task, Window};
use vessel_app_kit::TextField;
use vessel_app_link::paseo::{
    plugins::{
        Enablement, Inventory, Plugin, PluginError, PluginId,
        display_settings::{self, GroupBy, Snapshot, Values},
        marketplace::{DirectorySource, InstallSource, Listing, ListingDetail, ListingId},
    },
    transport::PaseoError,
};
use vessel_app_view::localization::{Plugins as Words, Translator};
use vessel_proto::plugins::PluginStatus;

use super::{Connection, Plugins, Read};
use effects::{Action, Reply};

pub(super) use draw::render;

pub(super) struct Market {
    view: Option<View>,
    pending: Option<Pending>,
    feedback: Option<Feedback>,
    consent: Option<Consent>,
    directory: TextField,
    title: TextField,
    prepared_title: Option<String>,
}

struct Pending {
    _task: Task<()>,
    abort: tokio::task::AbortHandle,
    changes_host: bool,
}

impl Drop for Pending {
    fn drop(&mut self) {
        self.abort.abort();
    }
}

enum View {
    Browse(Option<Vec<Listing>>),
    Listing(ListingId, Option<ListingDetail>),
    Directory,
    Installed {
        id: PluginId,
        status: Option<PluginStatus>,
        host: Option<Enablement>,
    },
    Display {
        id: PluginId,
        saved: Option<Snapshot>,
        draft: Option<Values>,
    },
}

#[derive(Clone)]
enum Consent {
    Install(InstallSource),
    EnableHost,
}

#[derive(Clone, Copy)]
enum Feedback {
    Permission,
    Refused,
    Uncertain,
    Unavailable,
    InvalidSource,
    InvalidSettings,
    Conflict,
    ReadFailed,
    Installed,
    Activated,
    Reloaded(PluginStatus),
    Saved,
}

impl Market {
    pub(super) fn new(
        words: Option<&'static Translator>,
        window: &mut Window,
        cx: &mut Context<'_, Plugins>,
    ) -> Self {
        let words = words.map(|translator| translator.plugins());
        let directory = TextField::new(
            words.map_or("", |text| text.paseo_market_path()),
            |page: &mut Plugins, value, _, cx| {
                page.inspect_market_path(&value, cx);
            },
            window,
            cx,
        );
        let title = TextField::new(
            words.map_or("", |text| text.paseo_market_display_title()),
            |page: &mut Plugins, value, _, cx| {
                page.save_market_settings(value, cx);
            },
            window,
            cx,
        );
        Self {
            view: None,
            pending: None,
            feedback: None,
            consent: None,
            directory,
            title,
            prepared_title: None,
        }
    }

    pub(super) fn is_open(&self) -> bool {
        self.view.is_some()
    }

    pub(super) fn busy(&self) -> bool {
        self.pending.is_some()
    }

    fn can_save_settings(&self) -> bool {
        !self.busy()
            && !matches!(
                self.feedback,
                Some(Feedback::Conflict | Feedback::Uncertain)
            )
    }

    pub(super) fn interrupted(&mut self) {
        if self
            .pending
            .take()
            .is_some_and(|pending| pending.changes_host)
        {
            self.feedback = Some(Feedback::Uncertain);
        }
        self.view = None;
        self.consent = None;
        self.prepared_title = None;
    }

    fn clear(&mut self) {
        self.view = None;
        self.feedback = None;
        self.consent = None;
        self.prepared_title = None;
    }

    pub(super) fn notice<'a>(&self, words: Words<'a>) -> Option<&'a str> {
        self.feedback.map(|state| state.words(words))
    }

    pub(super) fn settle(&mut self, window: &mut Window, cx: &mut Context<'_, Plugins>) {
        if let Some(title) = self.prepared_title.take() {
            self.title.set_text(&title, window, cx);
        }
    }
}

impl Plugins {
    pub(super) fn open_market(&mut self, cx: &mut Context<'_, Self>) {
        if self.market.busy() {
            return;
        }
        self.close_logs();
        self.close_surface();
        self.market.view = Some(View::Browse(None));
        self.run_market(Action::Browse, cx);
    }

    pub(super) fn open_installation(&mut self, id: PluginId, cx: &mut Context<'_, Self>) {
        if self.market.busy() || self.inventory_plugin(&id).is_none() {
            return;
        }
        self.market.clear();
        self.market.view = Some(View::Installed {
            id,
            status: None,
            host: None,
        });
        self.run_market(Action::ReadHost, cx);
    }

    fn close_market(&mut self, cx: &mut Context<'_, Self>) {
        if !self.market.busy() {
            self.market.clear();
            cx.notify();
        }
    }

    fn show_listing(&mut self, id: ListingId, cx: &mut Context<'_, Self>) {
        if self.market.busy() {
            return;
        }
        self.market.view = Some(View::Listing(id.clone(), None));
        self.run_market(Action::Listing(id), cx);
    }

    fn show_market_directory(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        if self.market.busy() {
            return;
        }
        self.market.clear();
        self.market.directory.clear(window, cx);
        self.market.view = Some(View::Directory);
        cx.notify();
    }

    fn inspect_market_path(&mut self, input: &str, cx: &mut Context<'_, Self>) {
        if self.market.busy() || !matches!(self.market.view, Some(View::Directory)) {
            return;
        }
        self.market.consent = None;
        match DirectorySource::new(input) {
            Ok(path) => self.run_market(Action::Inspect(path), cx),
            Err(error) => {
                self.market.feedback = Some(Feedback::from(error));
                cx.notify();
            }
        }
    }

    fn confirm_market(&mut self, cx: &mut Context<'_, Self>) {
        if self.market.busy() {
            return;
        }
        match self.market.consent.take() {
            Some(Consent::Install(source)) => self.run_market(Action::Install(source), cx),
            Some(Consent::EnableHost) => self.run_market(Action::EnableHost, cx),
            None => {}
        }
    }

    fn inventory_plugin(&self, id: &PluginId) -> Option<&Plugin> {
        match &self.inventory {
            Read::Ready(Inventory { plugins, .. }) => {
                plugins.iter().find(|plugin| &plugin.id == id)
            }
            Read::Loading | Read::Failed => None,
        }
    }

    fn show_display_settings(&mut self, id: PluginId, cx: &mut Context<'_, Self>) {
        if self.market.busy()
            || !self
                .inventory_plugin(&id)
                .is_some_and(display_settings::supports)
        {
            return;
        }
        self.market.view = Some(View::Display {
            id: id.clone(),
            saved: None,
            draft: None,
        });
        self.run_market(Action::ReadSettings(id), cx);
    }

    fn save_market_settings(&mut self, title: String, cx: &mut Context<'_, Self>) {
        if !self.market.can_save_settings() {
            return;
        }
        let Some(View::Display {
            id,
            saved: Some(saved),
            draft: Some(draft),
        }) = &self.market.view
        else {
            return;
        };
        let mut values = draft.clone();
        values.title = title;
        self.run_market(Action::SaveSettings(id.clone(), saved.clone(), values), cx);
    }

    fn set_market_group(&mut self, group: GroupBy, cx: &mut Context<'_, Self>) {
        if let Some(View::Display {
            draft: Some(draft), ..
        }) = &mut self.market.view
        {
            draft.group_by = group;
            cx.notify();
        }
    }

    fn toggle_market_metadata(&mut self, cx: &mut Context<'_, Self>) {
        if let Some(View::Display {
            draft: Some(draft), ..
        }) = &mut self.market.view
        {
            draft.show_metadata = !draft.show_metadata;
            cx.notify();
        }
    }

    fn run_market(&mut self, action: Action, cx: &mut Context<'_, Self>) {
        let Connection::Online(generation) = self.connection else {
            return;
        };
        if self.market.busy() {
            return;
        }
        let changes_host = action.changes_host();
        let client = self.page.client.clone();
        let request_client = client.clone();
        let request = self
            .page
            .runtime
            .spawn(async move { action.run(&request_client, generation).await });
        let abort = request.abort_handle();
        self.market.feedback = None;
        self.market.consent = None;
        let task = cx.spawn(async move |this, cx| {
            let result = request.await;
            let _closed = this.update(cx, |page, cx| {
                if page.accepts(&client, generation) {
                    page.market.pending = None;
                    page.market_received(result, changes_host, cx);
                }
            });
        });
        self.market.pending = Some(Pending {
            _task: task,
            abort,
            changes_host,
        });
        cx.notify();
    }

    fn market_received(
        &mut self,
        result: Result<Result<Reply, PluginError>, tokio::task::JoinError>,
        changes_host: bool,
        cx: &mut Context<'_, Self>,
    ) {
        match result {
            Ok(Ok(reply)) => self.apply_market_reply(reply, cx),
            Ok(Err(error)) => self.market.feedback = Some(Feedback::from(error)),
            Err(_) => self.market.feedback = Some(Feedback::Uncertain),
        }
        if changes_host && matches!(self.market.feedback, Some(Feedback::Uncertain)) {
            self.refresh(cx);
        }
        cx.notify();
    }

    fn apply_market_reply(&mut self, reply: Reply, cx: &mut Context<'_, Self>) {
        match reply {
            Reply::Browse(rows) => self.market.view = Some(View::Browse(Some(rows))),
            Reply::Listing(detail) => {
                self.market.view = Some(View::Listing(detail.listing.id.clone(), Some(detail)));
            }
            Reply::Inspected(source) => self.market.consent = Some(Consent::Install(source)),
            Reply::Installed(receipt) => {
                self.market.view = Some(View::Installed {
                    id: receipt.id,
                    status: Some(receipt.status),
                    host: None,
                });
                self.refresh(cx);
                self.run_market(Action::ReadHost, cx);
                self.market.feedback = Some(Feedback::Installed);
            }
            Reply::Host(value) => {
                if let Some(View::Installed { host, .. }) = &mut self.market.view {
                    *host = Some(value);
                }
            }
            Reply::Activated => {
                if let Some(View::Installed { host, .. }) = &mut self.market.view {
                    *host = Some(Enablement::Enabled);
                }
                self.market.feedback = Some(Feedback::Activated);
                self.refresh(cx);
            }
            Reply::Reloaded(status) => {
                if let Some(View::Installed {
                    status: displayed, ..
                }) = &mut self.market.view
                {
                    *displayed = Some(status);
                }
                self.market.feedback = Some(Feedback::Reloaded(status));
                self.refresh(cx);
            }
            Reply::Settings(snapshot) => self.apply_display_snapshot(snapshot),
            Reply::Saved(snapshot) => {
                self.apply_display_snapshot(snapshot);
                self.market.feedback = Some(Feedback::Saved);
            }
        }
    }

    fn apply_display_snapshot(&mut self, snapshot: Snapshot) {
        if let Some(View::Display {
            saved: current,
            draft,
            ..
        }) = &mut self.market.view
        {
            self.market.prepared_title = Some(snapshot.values.title.clone());
            *draft = Some(snapshot.values.clone());
            *current = Some(snapshot);
        }
    }
}

impl From<PluginError> for Feedback {
    fn from(error: PluginError) -> Self {
        match error {
            PluginError::Transport(PaseoError::PermissionDenied) => Self::Permission,
            PluginError::Transport(PaseoError::Refused) => Self::Refused,
            PluginError::Transport(
                PaseoError::OutcomeUnknown
                | PaseoError::RequestTimeout
                | PaseoError::Disconnected
                | PaseoError::StaleGeneration,
            )
            | PluginError::WrongPlugin
            | PluginError::Unconfirmed => Self::Uncertain,
            PluginError::UnsupportedContribution => Self::Unavailable,
            PluginError::InvalidSource => Self::InvalidSource,
            PluginError::InvalidSettings => Self::InvalidSettings,
            PluginError::SettingsConflict => Self::Conflict,
            PluginError::Transport(
                PaseoError::InvalidTarget
                | PaseoError::IdentityUnavailable
                | PaseoError::IdentityMismatch
                | PaseoError::ConnectFailed
                | PaseoError::PasswordRequired
                | PaseoError::CredentialRejected
                | PaseoError::IncompatibleProtocol
                | PaseoError::Protocol
                | PaseoError::RelayLaunchOverride
                | PaseoError::RelayEndpointInvalid
                | PaseoError::HostOffline
                | PaseoError::Busy
                | PaseoError::FrameTooLarge
                | PaseoError::EventLagged,
            )
            | PluginError::Response(_) => Self::ReadFailed,
        }
    }
}
