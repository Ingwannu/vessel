//! Vessel 1's desktop root. The native-node shell and its runtime never own a
//! connection from this entry point.

mod agents;
mod changes;
mod composer;
mod config;
mod files;
mod notices;
mod plugins;
mod projects;
mod schedules;
mod settings;
mod terminal;

mod navigation;
mod window;

use gpui::{AppContext as _, Application, Bounds, Entity, px, size};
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
}

/// Paseo's opaque IDs and daemon-side directory, scoped to one host.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Selection {
    project_id: Option<String>,
    workspace_id: Option<String>,
    workspace_cwd: Option<String>,
    agent_id: Option<String>,
}

/// Run the desktop against an existing Vessel 1 daemon.
pub(super) fn run(application: Application) {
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
            crate::motion::follow(cx);
            cx.on_window_closed(|cx, _closed| cx.quit()).detach();
            let (width, height) = crate::window_size();
            let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
            let options = vessel_app_kit::chrome::window_options(TITLE.to_owned(), bounds);
            match cx.open_window(options, move |window, cx| {
                crate::motion::note_renderer(window, cx);
                let desktop = cx.new(|cx| window::Desktop::new(endpoint, handle, cx));
                vessel_app_kit::root(desktop, window, cx)
            }) {
                Ok(_window) => cx.activate(true),
                Err(error) => {
                    tracing::error!(%error, "the Paseo desktop window could not open");
                    cx.quit();
                }
            }
        });
    // GPUI may finish while a connection attempt is waiting on a socket.
    runtime.shutdown_background();
}
