//! The selected Paseo host's settings entity. Connection generations fence
//! both reads and writes so reconnecting cannot replay or retarget an edit.

use gpui::{AnyView, App, AppContext as _, Context, SharedString, Task, Window};
use vessel_app_kit::TextField;
use vessel_app_link::paseo::{
    settings::{self, HostSettings, HostSwitch, Provider, SettingsError},
    transport::{PaseoClient, PaseoConnection, PaseoError, PaseoGeneration},
};

use super::PageContext;

mod draw;
pub(super) mod local_preferences;

const PROFILE_NAME_LABEL: &str = "Profile name";

pub(super) fn mount(page: &PageContext, window: &mut Window, cx: &mut App) -> AnyView {
    local_preferences::install(window, cx);
    cx.new(|cx| SettingsView::new(page.clone(), window, cx))
        .into()
}

#[derive(Clone, Copy)]
enum Connection {
    Connecting,
    Offline(PaseoError),
    Online(PaseoGeneration),
}

enum Change {
    Switch(HostSwitch, bool),
    Provider(String, bool),
    ProfileName {
        id: String,
        original_name: String,
        name: String,
    },
}

impl Change {
    async fn apply(
        self,
        client: &PaseoClient,
        generation: PaseoGeneration,
    ) -> Result<HostSettings, SettingsError> {
        match self {
            Self::Switch(setting, enabled) => {
                settings::set_switch(client, generation, setting, enabled).await
            }
            Self::Provider(id, enabled) => {
                settings::set_provider_enabled(client, generation, &id, enabled).await
            }
            Self::ProfileName {
                id,
                original_name,
                name,
            } => settings::rename_profile(client, generation, &id, &original_name, &name).await,
        }
    }
}

struct Work {
    _completion: Task<()>,
    abort: tokio::task::AbortHandle,
}

impl Drop for Work {
    fn drop(&mut self) {
        // Dropping a Tokio JoinHandle detaches it. On unmount or lost
        // generation, stop work that may still be preparing its write.
        self.abort.abort();
    }
}

struct SettingsView {
    page: PageContext,
    host_label: SharedString,
    connection: Connection,
    config: Option<HostSettings>,
    providers: Option<Vec<Provider>>,
    config_notice: Option<String>,
    providers_notice: Option<String>,
    save_notice: Option<(bool, String)>,
    selected_provider: Option<String>,
    selected_profile: Option<String>,
    profile_name: TextField,
    local_choice: Option<local_preferences::Choice>,
    busy: bool,
    work: Option<Work>,
    _connection_watch: Task<()>,
}

impl SettingsView {
    fn new(page: PageContext, window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        let profile_name = TextField::new(
            PROFILE_NAME_LABEL,
            |view: &mut Self, name, _, cx| view.rename(&name, cx),
            window,
            cx,
        );
        profile_name.set_accessible_label(PROFILE_NAME_LABEL, cx);
        cx.observe_global::<local_preferences::LocalPreferences>(|_, cx| cx.notify())
            .detach();
        let mut watch = page.client.connection();
        let connection_watch = cx.spawn(async move |view, cx| {
            loop {
                let connection = watch.borrow_and_update().clone();
                if view
                    .update(cx, |view, cx| view.on_connection(&connection, cx))
                    .is_err()
                {
                    break;
                }
                if watch.changed().await.is_err() {
                    let _closed =
                        view.update(cx, |view, cx| view.offline(PaseoError::Disconnected, cx));
                    break;
                }
            }
        });
        Self {
            page,
            host_label: "Selected host".into(),
            connection: Connection::Connecting,
            config: None,
            providers: None,
            config_notice: None,
            providers_notice: None,
            save_notice: None,
            selected_provider: None,
            selected_profile: None,
            profile_name,
            local_choice: None,
            busy: false,
            work: None,
            _connection_watch: connection_watch,
        }
    }

    fn on_connection(&mut self, state: &PaseoConnection, cx: &mut Context<'_, Self>) {
        match state {
            PaseoConnection::Connected {
                generation, server, ..
            } => {
                self.clear();
                self.host_label = server.hostname.clone().into();
                self.connection = Connection::Online(*generation);
                self.reload(false, cx);
            }
            PaseoConnection::Connecting => {
                self.clear();
                self.connection = Connection::Connecting;
            }
            PaseoConnection::Disconnected { error, .. } => self.offline(*error, cx),
        }
        cx.notify();
    }

    fn offline(&mut self, error: PaseoError, cx: &mut Context<'_, Self>) {
        self.clear();
        self.connection = Connection::Offline(error);
        cx.notify();
    }

    fn clear(&mut self) {
        self.work = None;
        self.config = None;
        self.providers = None;
        self.config_notice = None;
        self.providers_notice = None;
        self.save_notice = None;
        self.selected_provider = None;
        self.selected_profile = None;
        self.busy = false;
    }

    fn reload(&mut self, probe: bool, cx: &mut Context<'_, Self>) {
        let Connection::Online(generation) = self.connection else {
            return;
        };
        if self.busy {
            return;
        }
        self.busy = true;
        self.save_notice = None;
        self.selected_profile = None;
        let client = self.page.client.clone();
        let job = self.page.runtime.spawn(async move {
            let config = settings::read(&client, generation);
            let catalog = async {
                if probe {
                    settings::refresh_providers(&client, generation).await?;
                }
                settings::providers(&client, generation, None).await
            };
            tokio::join!(config, catalog)
        });
        let abort = job.abort_handle();
        let completion = cx.spawn(async move |view, cx| {
            let reply = job.await;
            let _closed = view.update(cx, |view, cx| {
                view.busy = false;
                match reply {
                    Ok((config, catalog)) => view.loaded(config, catalog),
                    Err(_) => {
                        view.config_notice =
                            Some("The settings request ended before completion.".to_owned());
                    }
                }
                cx.notify();
            });
        });
        self.work = Some(Work {
            _completion: completion,
            abort,
        });
        cx.notify();
    }

    fn loaded(
        &mut self,
        config: Result<HostSettings, SettingsError>,
        providers: Result<Vec<Provider>, SettingsError>,
    ) {
        self.config_notice = None;
        self.providers_notice = None;
        match config {
            Ok(config) => self.config = Some(config),
            Err(error) => {
                self.config = None;
                self.config_notice = Some(error.to_string());
            }
        }
        match providers {
            Ok(providers) => self.providers = Some(providers),
            Err(error) => {
                self.providers = None;
                self.providers_notice = Some(error.to_string());
            }
        }
        self.reconcile_selection();
    }

    fn reconcile_selection(&mut self) {
        if self.selected_profile.as_ref().is_some_and(|id| {
            self.config
                .as_ref()
                .is_none_or(|config| !config.profiles().iter().any(|profile| &profile.id == id))
        }) {
            self.selected_profile = None;
        }
        if self.selected_provider.as_ref().is_some_and(|id| {
            self.providers
                .as_ref()
                .is_none_or(|providers| !providers.iter().any(|provider| &provider.provider == id))
        }) {
            self.selected_provider = None;
        }
    }

    fn save(&mut self, change: Change, cx: &mut Context<'_, Self>) {
        let Connection::Online(generation) = self.connection else {
            return;
        };
        if self.busy || self.config.is_none() {
            return;
        }
        self.busy = true;
        self.save_notice = None;
        let client = self.page.client.clone();
        let job = self
            .page
            .runtime
            .spawn(async move { change.apply(&client, generation).await });
        let abort = job.abort_handle();
        let completion = cx.spawn(async move |view, cx| {
            let reply = job.await;
            let _closed = view.update(cx, |view, cx| {
                view.busy = false;
                view.save_notice = Some(match reply {
                    Ok(Ok(config)) => {
                        view.config = Some(config);
                        view.reconcile_selection();
                        (true, "Saved on this host.".to_owned())
                    }
                    Ok(Err(error)) => (false, error.to_string()),
                    Err(_) => (false, "The save ended before the host confirmed it. Reload to check the current value.".to_owned()),
                });
                cx.notify();
            });
        });
        self.work = Some(Work {
            _completion: completion,
            abort,
        });
        cx.notify();
    }

    fn rename(&mut self, name: &str, cx: &mut Context<'_, Self>) {
        let Some(id) = &self.selected_profile else {
            return;
        };
        let Some(config) = &self.config else { return };
        let Some(profile) = config.profiles().iter().find(|profile| &profile.id == id) else {
            return;
        };
        if name.trim() != profile.name {
            self.save(
                Change::ProfileName {
                    id: id.clone(),
                    original_name: profile.name.clone(),
                    name: name.to_owned(),
                },
                cx,
            );
        }
    }
}
