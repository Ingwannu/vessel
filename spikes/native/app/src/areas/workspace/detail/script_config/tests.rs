//! The selected project's native detail displays its exact parsed config.

use gpui::{AppContext as _, Render, TestAppContext};
use vessel_app_kit::ui::{Context, Entity, IntoElement, Window};
use vessel_proto::ProjectId;
use vessel_proto::scripts::{ScriptEntry, ScriptKind};
use vessel_proto::workspace::{ProjectInfo, ProjectState};

use super::super::Detail;
use super::*;
use crate::shell::{Shell, language_tests};

struct Probe {
    shell: Entity<Shell>,
    project: ProjectInfo,
}

impl Render for Probe {
    fn render(&mut self, _: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        self.shell.update(cx, |shell, cx| {
            let detail = shell.areas.workspace.page.detail.as_ref().unwrap();
            let tokens = vessel_app_kit::tokens(cx);
            super::super::render(shell, "fixture", &self.project, detail, &tokens, cx)
        })
    }
}

fn fixture(window: &mut Window, cx: &mut Context<'_, Probe>) -> Probe {
    let project = ProjectInfo {
        id: ProjectId::random(),
        name: "fixture".parse().unwrap(),
        root: "/fixture".into(),
        directory_identity: None,
        git: false,
        default_branch: None,
        state: ProjectState::Ready,
        created_at: chrono::DateTime::UNIX_EPOCH,
        revision: 1,
    };
    let shell = cx.new(|cx| {
        let mut shell = Shell::without_io(window, cx);
        shell.areas.workspace.page.detail = Some(Detail::new(project.id));
        shell
    });
    Probe { shell, project }
}

fn declared_ports() -> ProjectCommands {
    let mut scripts: Vec<_> = ["build", "check", "format", "lint", "test"]
        .into_iter()
        .map(|name| {
            ScriptEntry::new(
                name.parse().unwrap(),
                ScriptKind::Script,
                "fixture-command".parse().unwrap(),
                None,
                None,
            )
            .unwrap()
        })
        .collect();
    scripts.push(
        ScriptEntry::new(
            "preview".parse().unwrap(),
            ScriptKind::Service,
            "fixture-preview".parse().unwrap(),
            Some("fixtures".parse().unwrap()),
            Some("4321".parse().unwrap()),
        )
        .unwrap(),
    );
    ProjectCommands::Listed {
        setup: Vec::new(),
        teardown: Vec::new(),
        scripts,
        terminals: Vec::new(),
        service_ports: None,
        digest: "a".repeat(64).parse().unwrap(),
        approved: true,
        last_approved: None,
    }
}

#[gpui::test]
fn project_detail_shows_all_configured_entries_and_only_served_ports(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (probe, cx) = cx.add_window_view(fixture);
    cx.simulate_resize(gpui::size(gpui::px(900.0), gpui::px(1300.0)));
    let (shell, project) = probe.read_with(cx, |probe, _| (probe.shell.clone(), probe.project.id));
    let commands = declared_ports();
    shell.update(cx, |shell, cx| {
        shell.project_commands("fixture", ProjectId::random(), None, Ok(commands.clone()));
        cx.notify();
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("project-script-config").is_none());

    shell.update(cx, |shell, cx| {
        shell.project_commands("fixture", project, None, Ok(commands.clone()));
        cx.notify();
    });
    cx.run_until_parked();
    for name in ["build", "check", "format", "lint", "test", "preview"] {
        let selector = format!("configured-script-{name}").leak();
        assert!(cx.debug_bounds(selector).is_some(), "{name} is visible");
    }
    assert!(cx.debug_bounds("service · fixtures/ · port 4321").is_some());

    let unserved = commands
        .for_protocol(vessel_proto::PROTOCOL_VERSION)
        .unwrap();
    assert!(matches!(&unserved, ProjectCommands::Invalid { .. }));
    shell.update(cx, |shell, cx| {
        shell.project_commands("fixture", project, None, Ok(unserved));
        cx.notify();
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("project-script-config").is_none());

    shell.update(cx, |shell, cx| {
        shell.project_commands("fixture", project, None, Ok(ProjectCommands::None));
        cx.notify();
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("project-script-config").is_some());
    assert!(cx.debug_bounds("configured-script-preview").is_none());
}
