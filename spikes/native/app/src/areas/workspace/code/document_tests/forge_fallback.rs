//! Production header and guarded Link, ending in the recording launcher.

use std::path::Path;

use gpui::{Modifiers, TestAppContext, VisualTestContext};
use vessel_app_link::testing::Scenario;
use vessel_app_view::open_targets::{ForgeSite, TargetId};
use vessel_app_view::prefs::HeaderChoice;
use vessel_proto::workspace::{
    GitStatus, ORIGIN_WEB_HOST_PROTOCOL, OriginRepo, RelPath, WorkspaceRoot,
};
use vessel_proto::{
    Call, ErrorCode, Outcome, ProjectId, ProtocolVersion, Reply, SessionId, WireError,
};

use super::{Tab, finish_read, source_tests};
use crate::areas::workspace::open_targets::{Launched, Scratch, focus_primary, record_launches};
use crate::shell::Shell;

fn answer_header(
    scene: &mut Scenario,
    shell: &Shell,
    session: SessionId,
    project: ProjectId,
) -> vessel_app_link::workspace::code_source::Answer {
    answer_origin(
        scene,
        shell,
        session,
        project,
        OriginRepo {
            host: "gitlab.com".parse().unwrap(),
            web_host: None,
            path: "team/subgroup/repo".parse().unwrap(),
            kind: None,
        },
    )
}

fn answer_origin(
    scene: &mut Scenario,
    shell: &Shell,
    session: SessionId,
    project: ProjectId,
    origin: OriginRepo,
) -> vessel_app_link::workspace::code_source::Answer {
    let call = source_tests::next_workspace_call(scene, shell, "verify the header session");
    assert!(
        matches!(&call, Call::GetSession(ask) if ask.session == session),
        "{call:?}"
    );
    scene
        .reply(
            shell.fixture_link(),
            Outcome::Ok(Reply::GetSession(source_tests::metadata(session, project))),
        )
        .unwrap();
    let call = source_tests::next_workspace_call(scene, shell, "read the verified Git origin");
    assert!(
        matches!(&call, Call::GitStatus(ask) if ask.root == WorkspaceRoot::Project { project }),
        "{call:?}"
    );
    let status = GitStatus {
        branch: Some("feature/remote".parse().unwrap()),
        head: None,
        upstream: None,
        base: None,
        operation: None,
        files: Vec::new(),
        more: false,
        origin: Some(origin),
    };
    scene
        .reply(shell.fixture_link(), Outcome::Ok(Reply::GitStatus(status)))
        .unwrap();
    source_tests::answer(scene, shell)
}

fn press_header(cx: &mut VisualTestContext) {
    click(cx, "open-on-forge-primary");
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    cx.run_until_parked();
    let target = cx.debug_bounds(selector).unwrap();
    cx.simulate_click(target.center(), Modifiers::none());
    cx.run_until_parked();
}

fn prepare_checkout(
    scene: &mut Scenario,
    shell: &mut Shell,
    cwd: &Path,
    protocol: ProtocolVersion,
) -> (SessionId, ProjectId) {
    let context = scene.context();
    let (session, project) = source_tests::prepare(shell, &context);
    source_tests::root(scene, shell, session, project);
    source_tests::ready(scene, shell);
    let mut info = source_tests::metadata(session, project);
    info.spec.cwd = Some(cwd.to_path_buf());
    let machine = &mut shell.fleet.machines[0];
    machine.protocol = Some(protocol);
    machine.sessions = vec![vessel_app_view::Card::from_session(
        context.machine().as_str(),
        &info,
    )];
    shell.areas.workspace.code.tab = Tab::Files;
    shell.areas.workspace.code.target.as_mut().unwrap().cwd = Some(cwd.to_path_buf());
    (session, project)
}

#[gpui::test]
fn local_chooser_saves_forge_beside_editors_and_checks_the_selection_again_before_launch(
    cx: &mut TestAppContext,
) {
    let (bin, work) = (
        Scratch::new("mixed-forge-bin"),
        Scratch::new("mixed-forge-work"),
    );
    let vscode = bin.file("code");
    let (shell, cx, mut scene) = source_tests::setup(cx);
    let (session, project, launched) = shell.update_in(cx, |shell, window, cx| {
        window.activate_window();
        let (session, project) =
            prepare_checkout(&mut scene, shell, &work.0, ProtocolVersion::new(41));
        shell.add_flow_this_computer(vec![scene.context().node()], cx);
        cx.notify();
        (session, project, record_launches(shell, &bin.0))
    });
    click(cx, "open-in-editor-caret");
    assert!(cx.debug_bounds("combobox-row-1").is_some());
    assert!(cx.debug_bounds("combobox-row-2").is_none());
    click(cx, "open-in-editor-caret");
    shell.update(cx, |shell, cx| {
        shell.fleet.machines[0].protocol = Some(vessel_proto::PROTOCOL_VERSION);
        cx.notify();
    });
    cx.run_until_parked();
    let settle = |shell: &mut Shell,
                  cx: &mut vessel_app_kit::ui::Context<'_, Shell>,
                  scene: &mut Scenario| {
        let answer = answer_header(scene, shell, session, project);
        shell.workspace_source_answer(answer, cx);
    };
    shell.update(cx, |shell, cx| settle(shell, cx, &mut scene));
    click(cx, "open-in-editor-caret");
    click(cx, "combobox-row-2");
    shell.update(cx, |shell, _| {
        let host = scene.context();
        assert_eq!(
            shell
                .prefs
                .settings
                .preferred_editors
                .choice(host.machine().as_str(), project),
            Some(HeaderChoice::Forge(ForgeSite::GitLab))
        );
    });
    assert!(
        launched.asked().is_empty(),
        "selection only persists the preference"
    );
    click(cx, "open-in-editor-primary");
    shell.update(cx, |shell, cx| settle(shell, cx, &mut scene));
    let forge = Launched::Forge(
        "https://gitlab.com/team/subgroup/repo/-/tree/feature/remote"
            .parse()
            .unwrap(),
    );
    assert_eq!(launched.asked().as_slice(), std::slice::from_ref(&forge));

    click(cx, "open-in-editor-primary");
    click(cx, "open-in-editor-caret");
    click(cx, "combobox-row-0");
    shell.update(cx, |shell, cx| {
        settle(shell, cx, &mut scene);
        assert!(shell.areas.toasts.shown().is_none());
        let shown = shell.shown_workspace().unwrap();
        assert_eq!(
            shell
                .prefs
                .settings
                .preferred_editors
                .get(&shown.machine, project),
            Some(TargetId::VsCode)
        );
    });
    assert_eq!(launched.asked().as_slice(), std::slice::from_ref(&forge));
    click(cx, "open-in-editor-primary");
    assert_eq!(
        launched.asked(),
        [
            forge,
            Launched::Start(vscode, vec![work.0.clone().into_os_string()])
        ]
    );
    shell.update(cx, |shell, _| scene.close(shell.fixture_link()).unwrap());
}

#[gpui::test]
fn alias_web_host_requires_a_negotiated_peer_and_cannot_retarget_an_older_header_press(
    cx: &mut TestAppContext,
) {
    let (shell, cx, mut scene) = source_tests::setup(cx);
    let (session, project, launched) = shell.update_in(cx, |shell, window, cx| {
        window.activate_window();
        let cwd = std::env::temp_dir().join("fixture-ssh-alias-checkout");
        let (session, project) =
            prepare_checkout(&mut scene, shell, &cwd, ProtocolVersion::new(42));
        cx.notify();
        (
            session,
            project,
            record_launches(shell, Path::new("/no-local-probe")),
        )
    });
    let settle = |shell: &mut Shell,
                  cx: &mut vessel_app_kit::ui::Context<'_, Shell>,
                  scene: &mut Scenario,
                  host: &str| {
        let answer = answer_origin(
            scene,
            shell,
            session,
            project,
            OriginRepo {
                host: "github-work".parse().unwrap(),
                web_host: Some(host.parse().unwrap()),
                path: "fork-owned/repo".parse().unwrap(),
                kind: (host == "github.com").then_some(vessel_proto::forge::ForgeKind::Github),
            },
        );
        shell.workspace_source_answer(answer, cx);
    };
    cx.run_until_parked();
    shell.update(cx, |shell, cx| settle(shell, cx, &mut scene, "github.com"));
    cx.run_until_parked();
    assert!(cx.debug_bounds("open-on-forge-primary").is_none());
    assert!(launched.asked().is_empty());
    // The writer assigns and gates the positive arm. Until then a current
    // build must behave exactly like the old peer above.
    let Some(version) = ORIGIN_WEB_HOST_PROTOCOL else {
        shell.update(cx, |shell, _| scene.close(shell.fixture_link()).unwrap());
        return;
    };
    shell.update(cx, |shell, cx| {
        shell.fleet.machines[0].protocol = Some(version);
        cx.notify();
    });
    cx.run_until_parked();
    shell.update(cx, |shell, cx| settle(shell, cx, &mut scene, "github.com"));
    press_header(cx);
    shell.update(cx, |shell, cx| settle(shell, cx, &mut scene, "github.com"));
    let expected = [Launched::Forge(
        "https://github.com/fork-owned/repo/tree/feature/remote"
            .parse()
            .unwrap(),
    )];
    assert_eq!(launched.asked(), expected);
    press_header(cx);
    shell.update(cx, |shell, cx| {
        settle(shell, cx, &mut scene, "gitlab.com");
        scene.close(shell.fixture_link()).unwrap();
    });
    assert_eq!(launched.asked(), expected);
}

fn end_static_observation(
    scene: &mut Scenario,
    shell: &Shell,
    path: &RelPath,
    root: WorkspaceRoot,
) {
    let pending =
        source_tests::next_workspace_call(scene, shell, "observe the current Files opening");
    assert!(
        matches!(&pending, Call::ObserveFile(ask)
            if ask.path == *path && ask.root == root && ask.after.is_none()),
        "{pending:?}",
    );
    // This fixture supplies a static file. The separately tested live watch
    // may start here, but it must leave this opening's exact line intact.
    scene
        .reply(
            shell.fixture_link(),
            Outcome::Err(WireError::new(
                ErrorCode::Unsupported,
                "static fixture file",
            )),
        )
        .unwrap();
}

#[gpui::test]
fn remote_header_opens_the_requested_tree_or_blob_and_rejects_a_replaced_checkout(
    cx: &mut TestAppContext,
) {
    let (shell, cx, mut scene) = source_tests::setup(cx);
    let (session, project, launched) = shell.update_in(cx, |shell, window, cx| {
        window.activate_window();
        let context = scene.context();
        let (session, project) = source_tests::prepare(shell, &context);
        source_tests::root(&mut scene, shell, session, project);
        source_tests::ready(&mut scene, shell);
        let mut info = source_tests::metadata(session, project);
        let cwd = std::env::temp_dir().join("fixture-remote-checkout");
        info.spec.cwd = Some(cwd.clone());
        let machine = shell.fleet.machines.first_mut().unwrap();
        machine.protocol = Some(vessel_proto::PROTOCOL_VERSION);
        machine.sessions = vec![vessel_app_view::Card::from_session(
            context.machine().as_str(),
            &info,
        )];
        shell.areas.workspace.code.tab = Tab::Files;
        shell.areas.workspace.code.target.as_mut().unwrap().cwd = Some(cwd);
        cx.notify();
        (
            session,
            project,
            record_launches(shell, Path::new("/no-local-probe")),
        )
    });
    cx.run_until_parked();
    let settle = |shell: &mut Shell,
                  cx: &mut vessel_app_kit::ui::Context<'_, Shell>,
                  scene: &mut Scenario| {
        let answer = answer_header(scene, shell, session, project);
        shell.workspace_source_answer(answer, cx);
    };
    shell.update(cx, |shell, cx| settle(shell, cx, &mut scene));
    assert!(launched.asked().is_empty(), "discovery never opens a URL");
    press_header(cx);
    shell.update(cx, |shell, cx| settle(shell, cx, &mut scene));
    let tree = Launched::Forge(
        "https://gitlab.com/team/subgroup/repo/-/tree/feature/remote"
            .parse()
            .unwrap(),
    );
    assert_eq!(launched.asked(), std::slice::from_ref(&tree));

    let path: RelPath = "src/a #%.rs".parse().unwrap();
    shell.update(cx, |shell, cx| {
        shell.areas.workspace.code.tab = Tab::Files;
        shell.open_file_at(path.clone(), Some(4), cx);
        let call = source_tests::next_workspace_call(&mut scene, shell, "read the remote file");
        assert!(matches!(&call, Call::ReadFile(ask) if ask.path == path && ask.root == WorkspaceRoot::Project { project }), "{call:?}");
        finish_read(shell, &mut scene, cx);
    });
    cx.run_until_parked();
    shell.update(cx, |shell, _| {
        end_static_observation(&mut scene, shell, &path, WorkspaceRoot::Project { project });
    });
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("open-on-forge-primary").is_some(),
        "the current file must have its rendered Forge action",
    );
    // Mount the file and let its initial line reveal settle before focusing
    // the header, as a user does when tabbing to it after opening Files.
    shell.update_in(cx, |shell, window, cx| focus_primary(shell, window, cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    shell.update(cx, |shell, cx| settle(shell, cx, &mut scene));
    let blob = Launched::Forge(
        "https://gitlab.com/team/subgroup/repo/-/blob/feature/remote/src/a%20%23%25.rs#L4"
            .parse()
            .unwrap(),
    );
    assert_eq!(launched.asked(), [tree.clone(), blob.clone()]);

    press_header(cx);
    shell.update(cx, |shell, cx| {
        let late = answer_header(&mut scene, shell, session, project);
        shell
            .fleet
            .machines
            .first_mut()
            .unwrap()
            .sessions
            .first_mut()
            .unwrap()
            .detail
            .project = Some(ProjectId::random());
        shell.workspace_source_answer(late, cx);
        scene.close(shell.fixture_link()).unwrap();
    });
    assert_eq!(launched.asked(), [tree, blob]);
}
