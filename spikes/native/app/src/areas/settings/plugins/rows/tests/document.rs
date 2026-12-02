//! The repository fake plugin's Display select, driven through the host menu and typed Link commands.

use gpui::{AppContext as _, Entity, Modifiers, TestAppContext, VisualTestContext, point};
use tokio::sync::mpsc;
use vessel_app_kit::ui::px;
use vessel_app_link::plugins::{Answer, Ask};
use vessel_app_link::{Command, Link};
use vessel_app_view::connection::{ConnectionContext, ConnectionEpochs, MachineKey};
use vessel_app_view::plugins::{DocumentReply, DocumentRequest, Reply, Request};
use vessel_app_view::{Fleet, Machine, Reach};
use vessel_proto::RawJson;
use vessel_proto::plugins::{
    ChoiceOption, ClientCatalog, ClientDocument, ClientInstallation, Contribution,
    ContributionContent, Control, ControlContent, PluginAddress, PluginCatalog, PluginGeneration,
    PluginSettingsRead, PluginSettingsWrite, RuntimeGeneration, SettingsMessage, SettingsRevision,
    Surface, WritePluginSettings,
};

use super::{Probe, night, opened};
use crate::routes::Route;
use crate::shell::Shell;

fn catalog(connection: &ConnectionContext) -> Result<PluginCatalog, Box<dyn std::error::Error>> {
    let color = Control {
        id: "color".parse()?,
        content: ControlContent::SettingsSelect {
            settings: "display".parse()?,
            key: "color".parse()?,
            label: "Color".parse()?,
            hint: None,
            options: vec![
                ChoiceOption {
                    id: "blue".parse()?,
                    title: "Blue".parse()?,
                },
                ChoiceOption {
                    id: "red".parse()?,
                    title: "Red".parse()?,
                },
            ],
        },
    };
    let card = Control {
        id: "card".parse()?,
        content: ControlContent::Card {
            surface: Surface {
                controls: vec![color],
            },
        },
    };
    let screen = Contribution {
        id: "display".parse()?,
        title: "Display".parse()?,
        content: ContributionContent::SettingsScreen {
            surface: Surface {
                controls: vec![card],
            },
        },
    };
    let document = ClientDocument::new(Vec::new(), vec![screen], Vec::new())?;
    let installation = ClientInstallation::new(
        PluginAddress {
            node: connection.node(),
            plugin: night(),
            generation: RuntimeGeneration::random(),
        },
        document.required_client(),
        document,
    )?;
    Ok(PluginCatalog {
        generation: PluginGeneration::new(1),
        catalog: ClientCatalog::new(connection.node(), vec![installation])?,
        may_invoke: true,
    })
}

fn request(commands: &mut mpsc::Receiver<Command>) -> Option<Ask> {
    std::iter::from_fn(|| commands.try_recv().ok()).find_map(|command| {
        if let Command::PluginCatalog(ask) = command
            && matches!(&ask.request, Request::Document(..))
        {
            Some(ask)
        } else {
            None
        }
    })
}

fn answer(shell: &Entity<Shell>, cx: &mut VisualTestContext, ask: &Ask, reply: DocumentReply) {
    shell.update(cx, |shell, cx| {
        shell.plugin_catalog_answer(
            Answer {
                machine: ask.machine.clone(),
                ticket: ask.ticket,
                result: Ok(Reply::Document(reply)),
            },
            cx,
        );
    });
    cx.run_until_parked();
}

fn click(cx: &mut VisualTestContext, element: &'static str) -> bool {
    let Some(bounds) = cx.debug_bounds(element) else {
        return false;
    };
    cx.simulate_click(bounds.center(), Modifiers::none());
    cx.run_until_parked();
    true
}

fn read(ask: &Ask, host: &ConnectionContext) -> bool {
    ask.machine == *host.machine()
        && matches!(&ask.request,
        Request::Document(connection, DocumentRequest::Read(request))
            if connection == host && request.plugin == night() && request.settings.as_str() == "display")
}

fn write(ask: &Ask, host: &ConnectionContext) -> Option<WritePluginSettings> {
    if ask.machine != *host.machine() {
        return None;
    }
    let Request::Document(connection, DocumentRequest::Write(request)) = &ask.request else {
        return None;
    };
    (connection == host && request.plugin == night() && request.settings.as_str() == "display")
        .then(|| request.clone())
}

fn open_host_menu(
    shell: &Entity<Shell>,
    cx: &mut VisualTestContext,
    host: &ConnectionContext,
    catalog: &PluginCatalog,
) {
    cx.update(|window, cx| {
        shell.update(cx, |shell, cx| {
            opened(shell);
            shell.route = Route::Settings;
            shell.fleet = Fleet {
                machines: vec![Machine {
                    connection_epoch: Some(host.epoch()),
                    node: Some(host.node()),
                    name: host.machine().as_str().to_owned(),
                    reach: Reach::Online,
                    sessions: Vec::new(),
                    agents: Vec::new(),
                    protocol: Some(vessel_proto::PROTOCOL_VERSION),
                    version: None,
                }],
                read_at: None,
            };
            for (machine, read) in shell.areas.plugin_catalogs.sync(&shell.fleet) {
                let _watch = shell.areas.plugin_catalogs.answered(
                    &machine,
                    read.ticket,
                    Ok(Reply::Catalog(catalog.clone())),
                );
            }
            shell.plugins_menu_activate(night(), point(px(200.0), px(120.0)), window, cx);
        });
    });
    cx.run_until_parked();
}

fn ready(revision: SettingsRevision, values: RawJson) -> DocumentReply {
    DocumentReply::Read(PluginSettingsRead::Ready { revision, values })
}

#[gpui::test]
fn plugin_settings_select_saves_and_reloads_only_at_the_original_host_revision(
    cx: &mut TestAppContext,
) {
    crate::shell::language_tests::init(cx);
    let (link, mut commands) = Link::detached(16).unwrap();
    let (probe, cx) = cx.add_window_view(move |window, cx| Probe {
        shell: cx.new(|cx| Shell::with_test_link(window, cx, link)),
    });
    let shell = probe.update(cx, |probe, _cx| probe.shell.clone());
    let handle = cx.update(|window, _| window.window_handle());
    assert!(cx.simulate_accessibility_activation(handle));
    let mut epochs = ConnectionEpochs::default();
    let host = epochs
        .admit(
            MachineKey::from_book("laptop"),
            vessel_proto::NodeId::random(),
        )
        .unwrap();
    let catalog =
        catalog(&host).unwrap_or_else(|error| panic!("settings catalog fixture: {error}"));
    open_host_menu(&shell, cx, &host, &catalog);
    assert!(click(cx, "menu-row-3"));
    let opening = request(&mut commands).expect("opening reads the bound settings");
    assert!(read(&opening, &host));
    let defaults = RawJson::from_text(r#"{"color":"blue","size":1}"#).unwrap();
    answer(
        &shell,
        cx,
        &opening,
        ready(SettingsRevision::missing(), defaults.clone()),
    );

    assert!(click(cx, "plugin-control-settings-choice-red"));
    let stale = request(&mut commands).expect("selecting Red saves the document");
    let stale_write = write(&stale, &host).expect("the original host and document get the write");
    assert_eq!(stale_write.revision, SettingsRevision::missing());
    // The editor serializes an ordered object, so the exact payload includes the sibling.
    assert_eq!(stale_write.values.as_text(), r#"{"color":"red","size":1}"#);
    answer(
        &shell,
        cx,
        &stale,
        DocumentReply::Written(PluginSettingsWrite::Conflict {
            error: SettingsMessage::bounded("Settings changed on another client."),
        }),
    );
    let late_read = ready(SettingsRevision::missing(), defaults);
    answer(&shell, cx, &opening, late_read);
    assert!(click(cx, "plugin-control-settings-choice-red"));
    assert!(
        request(&mut commands).is_none(),
        "a conflict and late old read cannot enable editing"
    );

    assert!(click(cx, "plugin-settings-document-reload"));
    let reload = request(&mut commands).expect("Reload reads the same document");
    assert!(read(&reload, &host));
    let fresh = SettingsRevision::from_sha256_hex(&"1".repeat(64)).unwrap();
    answer(
        &shell,
        cx,
        &reload,
        ready(
            fresh.clone(),
            RawJson::from_text(r#"{"color":"blue","size":2}"#).unwrap(),
        ),
    );
    assert!(click(cx, "plugin-control-settings-choice-red"));
    let save = request(&mut commands).expect("a reload enables saving again");
    let updated = write(&save, &host).expect("the save still targets the original document");
    assert_eq!(updated.revision, fresh);
    assert_eq!(updated.values.as_text(), r#"{"color":"red","size":2}"#);
    let saved = SettingsRevision::from_sha256_hex(&"2".repeat(64)).unwrap();
    answer(
        &shell,
        cx,
        &save,
        DocumentReply::Written(PluginSettingsWrite::Saved {
            revision: saved.clone(),
            values: updated.values.clone(),
        }),
    );
    assert!(click(cx, "plugin-settings-document-reload"));
    let after_save = request(&mut commands).expect("a saved document can be reloaded");
    assert!(read(&after_save, &host));
    answer(&shell, cx, &after_save, ready(saved, updated.values));

    let replacement = epochs.admit(host.machine().clone(), host.node()).unwrap();
    shell.update(cx, |shell, cx| {
        shell.fleet.machines.first_mut().unwrap().connection_epoch = Some(replacement.epoch());
        cx.notify();
    });
    cx.run_until_parked();
    assert!(click(cx, "plugin-settings-document-reload"));
    assert!(click(cx, "plugin-control-settings-choice-blue"));
    assert!(
        request(&mut commands).is_none(),
        "a reconnect requires reopening the screen"
    );
}
