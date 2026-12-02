//! Fixture-only header discovery, native selection and withdrawal.

use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use vessel_app_link::plugins::{Answer, Ask};
use vessel_app_link::{Command, Link};
use vessel_app_view::board::{CardDetail, RunsIn};
use vessel_app_view::plugins::{Reply, Request};
use vessel_app_view::{Attention, Card, Fleet, Machine, Phrase, Reach};
use vessel_proto::plugins::{
    Action, Availability, Button, ButtonBehavior, ClientCatalog, ClientDocument,
    ClientInstallation, Contribution, ContributionContent, InvokeContext, PluginAddress,
    PluginCatalog, PluginGeneration, RuntimeGeneration,
};
use vessel_proto::{ProjectId, RawJson, SessionId, WorkspaceId};

use crate::areas::labels::fixtures::{Sent, followed_session};
use crate::areas::session::Open;

use super::*;

fn catalog(address: PluginAddress, workspace: WorkspaceId, slot: ButtonSlot) -> PluginCatalog {
    let method: vessel_proto::plugins::RpcName = "notes.open".parse().unwrap();
    let button = Button {
        title: "Notes".parse().unwrap(),
        availability: Availability::Enabled,
        behavior: ButtonBehavior::Action {
            action: Action::Invoke {
                method: method.clone(),
                input: RawJson::empty_object(),
            },
        },
    };
    let item = |id: &str, content| Contribution {
        id: id.parse().unwrap(),
        title: "Open notes".parse().unwrap(),
        content,
    };
    let items = match slot {
        ButtonSlot::Header => vec![item(
            "open",
            ContributionContent::HeaderButton { workspace, button },
        )],
        ButtonSlot::Composer(agent) => vec![
            item(
                "open",
                ContributionContent::ComposerPill {
                    workspace,
                    agent,
                    button: button.clone(),
                },
            ),
            item(
                "other",
                ContributionContent::ComposerPill {
                    workspace,
                    agent: SessionId::random(),
                    button,
                },
            ),
        ],
    };
    let node = address.node;
    let document = ClientDocument::new(vec![method], items, Vec::new()).unwrap();
    let installation =
        ClientInstallation::new(address, document.required_client(), document).unwrap();
    PluginCatalog {
        generation: PluginGeneration::new(2),
        catalog: ClientCatalog::new(node, vec![installation]).unwrap(),
        may_invoke: true,
    }
}

fn ask(sent: &mut Sent) -> Ask {
    loop {
        if let Command::PluginCatalog(ask) = sent.try_recv().expect("plugin catalog request") {
            return ask;
        }
    }
}

fn fixture_card(session: SessionId, project: ProjectId) -> Card {
    Card {
        session,
        title: "Fixture".into(),
        machine: "fixture".into(),
        agent: "Fixture".into(),
        structured: true,
        live: true,
        lane: None,
        phrase: Phrase::Starting,
        attention: Attention::AtRest,
        at: chrono::DateTime::UNIX_EPOCH,
        detail: CardDetail {
            runs_in: Some(RunsIn::Checkout(project)),
            ..CardDetail::default()
        },
    }
}

struct Fixture<'a> {
    shell: Entity<Shell>,
    cx: &'a mut VisualTestContext,
    sent: Sent,
    watch: Ask,
    project: ProjectId,
    generation: RuntimeGeneration,
}

fn setup(cx: &mut TestAppContext, session: SessionId, slot: ButtonSlot) -> Fixture<'_> {
    crate::shell::language_tests::init(cx);
    let (link, mut sent) = Link::detached(64).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    cx.simulate_resize(gpui::size(gpui::px(1280.0), gpui::px(900.0)));
    let workspace = WorkspaceId::random();
    let project = ProjectId::random();
    let generation = RuntimeGeneration::random();
    shell.update_in(cx, |shell, _window, cx| {
        let connection = followed_session(shell, &mut sent, session, workspace, cx);
        let card = fixture_card(session, project);
        shell.areas.session.open = Some(Open::of(&card));
        shell.route = Route::Session;
        shell.fleet = Fleet {
            machines: vec![Machine {
                connection_epoch: Some(connection.epoch()),
                node: Some(connection.node()),
                name: card.machine.clone(),
                reach: Reach::Online,
                sessions: vec![card],
                agents: Vec::new(),
                protocol: Some(vessel_proto::PROTOCOL_VERSION),
                version: None,
            }],
            read_at: None,
        };
        shell.plugin_catalogs_fleet();
        let read = ask(&mut sent);
        assert_eq!(read.request, Request::Catalog);
        let address = PluginAddress {
            node: connection.node(),
            plugin: "notes".parse().unwrap(),
            generation,
        };
        shell.plugin_catalog_answer(
            Answer {
                machine: read.machine,
                ticket: read.ticket,
                result: Ok(Reply::Catalog(catalog(address, workspace, slot))),
            },
            cx,
        );
    });
    let watch = ask(&mut sent);
    assert_eq!(watch.request, Request::Watch(PluginGeneration::new(2)));
    cx.run_until_parked();
    Fixture {
        shell,
        cx,
        sent,
        watch,
        project,
        generation,
    }
}

#[gpui::test]
fn header_button_uses_workspace_context_and_disappears_on_withdrawal(cx: &mut TestAppContext) {
    let Fixture {
        shell,
        cx,
        mut sent,
        watch,
        project,
        generation,
    } = setup(cx, SessionId::random(), ButtonSlot::Header);
    let button = cx.debug_bounds("plugin-header-notes:open").unwrap();
    cx.simulate_click(button.center(), Modifiers::none());
    let Request::Invoke(invoke) = ask(&mut sent).request else {
        panic!("header button should invoke a declared method");
    };
    assert_eq!(invoke.generation, generation);
    assert_eq!(invoke.method.as_str(), "notes.open");
    assert_eq!(
        invoke.context,
        InvokeContext::Workspace {
            project,
            worktree: None
        }
    );
    shell.update_in(cx, |shell, _window, cx| {
        shell.plugin_catalog_answer(
            Answer {
                machine: watch.machine,
                ticket: watch.ticket,
                result: Ok(Reply::Generation(PluginGeneration::new(3))),
            },
            cx,
        );
    });
    let reread = ask(&mut sent);
    assert_eq!(reread.request, Request::Catalog);
    cx.run_until_parked();
    assert!(cx.debug_bounds("plugin-header-notes:open").is_none());
}

#[gpui::test]
fn composer_pill_only_invokes_for_its_declared_agent(cx: &mut TestAppContext) {
    let agent = SessionId::random();
    let Fixture {
        cx,
        mut sent,
        generation,
        project,
        ..
    } = setup(cx, agent, ButtonSlot::Composer(agent));
    assert!(cx.debug_bounds("plugin-composer-notes:other").is_none());
    assert!(cx.debug_bounds("plugin-header-notes:open").is_none());
    let pill = cx.debug_bounds("plugin-composer-notes:open").unwrap();
    cx.simulate_click(pill.center(), Modifiers::none());
    let Request::Invoke(invoke) = ask(&mut sent).request else {
        panic!("composer pill should invoke a declared method");
    };
    assert_eq!(invoke.generation, generation);
    assert_eq!(
        invoke.context,
        InvokeContext::Agent {
            project,
            worktree: None,
            agent
        }
    );
}
