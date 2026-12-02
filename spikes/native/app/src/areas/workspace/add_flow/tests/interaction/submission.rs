//! Mutation progress and completion reached from the same real sidebar.

use vessel_proto::registry::OPEN_PROJECT_WORKSPACE_PROTOCOL;
use vessel_proto::workspace::{CloneStage, ProjectInfo, ProjectState};

use super::*;

fn fixture_project(root: &str, state: ProjectState) -> ProjectInfo {
    ProjectInfo {
        id: "00000000-0000-4000-8000-000000000067".parse().unwrap(),
        name: "fixture-project".parse().unwrap(),
        root: root.into(),
        git: false,
        default_branch: None,
        state,
        created_at: chrono::DateTime::UNIX_EPOCH,
        revision: 1,
        directory_identity: None,
    }
}

fn draft_for(
    shell: &Entity<Shell>,
    cx: &mut VisualTestContext,
    scene: &mut Scenario,
    project: ProjectId,
) {
    assert!(!shown(cx, "flow-sheet"));
    shell.read_with(cx, |shell, _| {
        assert_eq!(
            shell.chosen_place().map(|place| place.project),
            Some(project)
        );
        let calls = scene.transcript(shell.fixture_link()).unwrap();
        assert!(
            !calls
                .iter()
                .any(|call| matches!(call, Call::CreateSession(_) | Call::CreateWorktree(_)))
        );
    });
}

#[gpui::test]
fn sidebar_directory_registration_opens_the_project_draft_without_creating_a_session(
    cx: &mut TestAppContext,
) {
    let (shell, cx, mut scene) = setup(cx);
    let protocol = OPEN_PROJECT_WORKSPACE_PROTOCOL.max(PROJECT_DIRECTORY_PROTOCOL);
    open_from_sidebar(&shell, cx, &scene, protocol);
    cx.simulate_input("/home/me/registered");
    last_millisecond(&shell, cx, &mut scene, 0);
    search_folders(request(&shell, cx, &mut scene), "/home/me/registered");
    answer(&shell, cx, &mut scene, folders(&["/home/me/registered"]));
    cx.simulate_keystrokes("enter");
    let original = scene.context();
    let Call::AddProject(add) = request(&shell, cx, &mut scene) else {
        panic!("expected directory registration on the fixture connection");
    };
    assert_eq!(add.path, std::path::Path::new("/home/me/registered"));
    assert_eq!(
        add.exact_node,
        OPEN_PROJECT_WORKSPACE_PROTOCOL.map(|_| original.node())
    );
    let ticket = shell.read_with(cx, |shell, _| {
        let sheet = &shell.areas.workspace.add_flow;
        let ticket = sheet.open.as_ref().unwrap().submission.unwrap();
        assert_eq!(
            sheet.pending.get(&ticket).map(|request| &request.host),
            Some(&original)
        );
        ticket
    });
    let project = fixture_project("/home/me/registered", ProjectState::Ready);
    let id = project.id;
    shell.update_in(cx, |shell, _window, cx| {
        scene
            .reply(
                shell.fixture_link(),
                Outcome::Ok(Reply::AddProject(project)),
            )
            .unwrap();
        let (from, answer) = workspace_answer(&mut scene, shell);
        assert_eq!(from, original.machine().as_str());
        assert!(
            matches!(&answer, Answer::Took { ticket: Some(got), form: Form::Folder, .. }
            if *got == ticket)
        );
        assert!(shell.workspace_answer(&from, answer, cx));
        cx.notify();
    });
    cx.run_until_parked();
    draft_for(&shell, cx, &mut scene, id);
    close(&shell, cx, &mut scene);
}

fn begin_watched_clone(
    shell: &Entity<Shell>,
    cx: &mut VisualTestContext,
    scene: &mut Scenario,
) -> ProjectInfo {
    let protocol = REPOSITORY_SEARCH_PROTOCOL.max(PROJECT_DIRECTORY_PROTOCOL);
    open_from_sidebar(shell, cx, scene, protocol);
    press_tab(cx, "2");
    search_repositories(request(shell, cx, scene), "");
    answer(shell, cx, scene, ready_repositories(&["acme/widgets"]));
    cx.simulate_keystrokes("enter");
    assert!(matches!(request(shell, cx, scene), Call::CloneProject(_)));
    let project = fixture_project(
        "/home/me/dev/widgets",
        ProjectState::Cloning {
            stage: CloneStage::Connecting,
            percent: None,
        },
    );
    let id = project.id;
    answer(
        shell,
        cx,
        scene,
        Outcome::Ok(Reply::CloneProject(project.clone())),
    );
    assert!(shown(cx, "add-flow-progress"));
    assert!(matches!(
        request(shell, cx, scene),
        Call::GetProject(ask) if ask.project == id && ask.changed_from == Some(1)
    ));
    project
}

#[gpui::test]
fn sidebar_clone_stays_pending_until_the_watcher_approves_the_project_draft(
    cx: &mut TestAppContext,
) {
    let (shell, cx, mut scene) = setup(cx);
    let mut project = begin_watched_clone(&shell, cx, &mut scene);
    let id = project.id;
    cx.simulate_keystrokes("enter");
    assert_eq!(
        call_count(&shell, cx, &mut scene),
        3,
        "no repeat clone while watching"
    );
    project.revision = 2;
    project.state = ProjectState::Ready;
    answer(
        &shell,
        cx,
        &mut scene,
        Outcome::Ok(Reply::GetProject(project)),
    );
    draft_for(&shell, cx, &mut scene, id);
    close(&shell, cx, &mut scene);
}

#[gpui::test]
fn sidebar_clone_watch_refusal_releases_the_pending_form_in_place(cx: &mut TestAppContext) {
    let (shell, cx, mut scene) = setup(cx);
    let _accepted = begin_watched_clone(&shell, cx, &mut scene);
    answer(&shell, cx, &mut scene, no_search());
    assert!(shown(cx, "add-flow-page-error"));
    assert!(!shown(cx, "add-flow-progress"));
    shell.read_with(cx, |shell, _| {
        let open = shell.areas.workspace.add_flow.open.as_ref().unwrap();
        assert_eq!(open.flow.page().kind.id(), PageId::GithubSearch);
        assert!(!open.flow.page().submitting);
        assert!(shell.chosen_place().is_none());
    });
    cx.simulate_input("edited");
    cx.run_until_parked();
    shell.read_with(cx, |shell, cx| {
        let sheet = &shell.areas.workspace.add_flow;
        assert_eq!(sheet.field.text(cx), "edited");
    });
    assert_eq!(call_count(&shell, cx, &mut scene), 3);
    close(&shell, cx, &mut scene);
}

#[gpui::test]
fn sidebar_new_directory_shows_create_progress_and_admits_one_pending_submit(
    cx: &mut TestAppContext,
) {
    let (shell, cx, mut scene) = setup(cx);
    open_from_sidebar(&shell, cx, &scene, PROJECT_DIRECTORY_PROTOCOL);
    press_tab(cx, "3");
    cx.simulate_input("workshop");
    cx.run_until_parked();
    cx.simulate_keystrokes("enter");
    assert!(shown(cx, "add-flow-progress"));
    assert!(matches!(
        request(&shell, cx, &mut scene),
        Call::CreateProjectDirectory(ask) if ask.name.as_str() == "workshop"
    ));
    cx.simulate_keystrokes("enter");
    assert_eq!(call_count(&shell, cx, &mut scene), 1);
    answer(&shell, cx, &mut scene, no_search());
    assert!(shown(cx, "add-flow-page-error"));
    close(&shell, cx, &mut scene);
}
