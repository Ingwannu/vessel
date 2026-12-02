//! Vessel 1's desktop root. The native-node shell and its runtime never own a
//! connection from this entry point.

mod agents;
mod browser;
mod changes;
mod composer;
mod config;
mod daemon_start;
mod desktop_entry;
mod files;
mod host_setup;
#[cfg(target_os = "macos")]
mod macos_frame;
#[cfg(target_os = "macos")]
mod macos_renderer_log;
mod notices;
mod plugins;
mod projects;
mod schedules;
mod settings;
mod terminal;

mod navigation;
mod window;

use gpui::{App, AppContext as _, Application, Bounds, Entity, px, size};
use tokio::runtime::{Builder, Handle};
use vessel_app_link::paseo::transport::PaseoClient;

const TITLE: &str = "Vessel GPUI";

#[cfg(target_os = "windows")]
const APP_ID: &str = "Vessel.Gpui";
#[cfg(target_os = "macos")]
const APP_ID: &str = "net.teamwicked.vessel.gpui";
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
const APP_ID: &str = "vessel-gpui";

/// The authenticated client and navigation state owned by one host mount.
#[derive(Clone)]
struct PageContext {
    client: PaseoClient,
    runtime: Handle,
    selection: Entity<Selection>,
    workspace_restore: Entity<WorkspaceRestore>,
    local_desktop: Option<desktop_entry::workspace::LocalDesktop>,
}

impl PageContext {
    /// Check immediately before applying a validated passive restore. A
    /// daemon response can arrive after desktop or manual navigation.
    fn may_restore_workspace(&self, cx: &App) -> bool {
        *self.workspace_restore.read(cx) == WorkspaceRestore::Available
    }

    fn prevent_workspace_restore(&self, cx: &mut App) {
        self.workspace_restore.update(cx, |restore, _| {
            *restore = WorkspaceRestore::Blocked;
        });
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WorkspaceRestore {
    Available,
    Blocked,
}

/// Paseo's opaque IDs and daemon-side directory, scoped to one host.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Selection {
    project_id: Option<String>,
    workspace_id: Option<String>,
    workspace_cwd: Option<String>,
    agent_id: Option<String>,
}

/// Own the desktop activation inbox before creating a GPUI application.
pub(super) struct Startup(desktop_entry::LaunchInbox);

impl Startup {
    /// Forward a secondary launch, or retain the inbox for this window.
    pub(super) fn prepare() -> Option<Self> {
        #[cfg(target_os = "macos")]
        macos_renderer_log::install();
        desktop_entry::LaunchInbox::start(std::env::args_os().skip(1)).map(Self)
    }
}

/// Run the desktop against the configured Vessel 1 daemon.
pub(super) fn run(application: Application, startup: Startup) {
    startup.0.register_urls(&application);
    let endpoint = config::from_environment();
    let runtime = match Builder::new_multi_thread()
        .worker_threads(1)
        .thread_name("vessel-gpui-link")
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            tracing::error!(%error, "the Paseo connection runtime could not start");
            return;
        }
    };
    let handle = runtime.handle().clone();
    application
        .with_assets(vessel_app_kit::Assets)
        .run(move |cx| {
            if let Err(error) = vessel_app_kit::init(cx, crate::scheme_choice()) {
                tracing::error!(%error, "the kit could not start");
                cx.quit();
                return;
            }
            cx.set_app_identity(APP_ID, TITLE);
            notices::install_desktop(cx, startup.0.notification_sender());
            projects::install_workspace_persistence(&handle, cx);
            cx.on_app_quit(|cx| {
                // Window close and OS Quit both reach this hook before the
                // transport runtime shuts down.
                projects::flush_workspace_persistence(cx);
                std::future::ready(())
            })
            .detach();
            crate::motion::follow(cx);
            cx.on_window_closed(|cx, _closed| cx.quit()).detach();
            let (width, height) = crate::window_size();
            let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
            let options = vessel_app_kit::chrome::window_options(TITLE.to_owned(), bounds);
            match cx.open_window(options, move |window, cx| {
                crate::motion::note_renderer(window, cx);
                settings::local_preferences::install(window, cx);
                let desktop = cx.new(|cx| {
                    let mut desktop = window::Desktop::new(endpoint, handle, cx);
                    desktop.track_window(startup.0, window, cx);
                    desktop
                });
                let root = vessel_app_kit::root(desktop, window, cx);
                #[cfg(target_os = "macos")]
                macos_frame::window_root_ready(window);
                root
            }) {
                Ok(_window) => {
                    #[cfg(target_os = "macos")]
                    macos_frame::window_opened();
                    cx.activate(true);
                }
                Err(error) => {
                    tracing::error!(%error, "the Paseo desktop window could not open");
                    cx.quit();
                }
            }
        });
    // GPUI may finish while a connection attempt is waiting on a socket.
    runtime.shutdown_background();
}
