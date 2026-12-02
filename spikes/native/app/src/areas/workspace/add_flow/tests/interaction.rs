//! Search and navigation from the real sidebar button, with real framed asks.

mod submission;

use std::time::Duration;

use gpui::{Entity, Modifiers, VisualTestContext, px, size};
use vessel_app_view::settings::Section;
use vessel_app_view::workspace::add_flow::repositories::REPOSITORY_ROWS;
use vessel_proto::forge::{
    ForgeAccess, GhState, REPOSITORY_SEARCH_PROTOCOL, Repository, RepositoryList, Visibility,
};
use vessel_proto::workspace::{GitVersion, ProjectList};
use vessel_proto::{ErrorCode, WireError};

use super::*;

fn draw(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

pub(super) fn click(cx: &mut VisualTestContext, id: &'static str) {
    draw(cx);
    let bounds = cx
        .debug_bounds(id)
        .unwrap_or_else(|| panic!("missing {id}"));
    cx.simulate_click(bounds.center(), Modifiers::none());
    draw(cx);
}

pub(super) fn shown(cx: &mut VisualTestContext, id: &'static str) -> bool {
    draw(cx);
    cx.debug_bounds(id).is_some()
}

fn desktop(cx: &mut VisualTestContext) {
    cx.simulate_resize(size(px(1280.0), px(800.0)));
    cx.update(|window, _| window.activate_window());
}

fn read_fixture_projects(
    shell: &mut Shell,
    scene: &Scenario,
    protocol: Option<ProtocolVersion>,
    cx: &mut Context<'_, Shell>,
) -> String {
    let name = machine(shell, scene, protocol);
    let answer = Answer::Projects(Ok(ProjectList {
        git: GitSupport::Found {
            version: GitVersion::MINIMUM,
        },
        projects: Vec::new(),
        more: false,
    }));
    assert!(shell.workspace_answer(&name, answer, cx));
    cx.notify();
    name
}

fn open_from_sidebar(
    shell: &Entity<Shell>,
    cx: &mut VisualTestContext,
    scene: &Scenario,
    protocol: Option<ProtocolVersion>,
) {
    desktop(cx);
    shell.update_in(cx, |shell, _window, cx| {
        let _machine = read_fixture_projects(shell, scene, protocol, cx);
    });
    click(cx, "sidebar-add-project");
    assert!(shown(cx, "flow-sheet"));
}

pub(super) fn open_from_projects_settings(
    shell: &Entity<Shell>,
    cx: &mut VisualTestContext,
    scene: &Scenario,
) -> String {
    desktop(cx);
    let name = shell.update_in(cx, |shell, window, cx| {
        let name = read_fixture_projects(shell, scene, PROJECT_DIRECTORY_PROTOCOL, cx);
        shell.open_settings(Some(Section::Projects), window, cx);
        name
    });
    click(cx, "settings-add-project");
    assert!(shown(cx, "flow-sheet"));
    name
}

fn answer(
    shell: &Entity<Shell>,
    cx: &mut VisualTestContext,
    scene: &mut Scenario,
    outcome: Outcome,
) {
    shell.update_in(cx, |shell, _window, cx| {
        scene.reply(shell.fixture_link(), outcome).unwrap();
        let (from, answer) = workspace_answer(scene, shell);
        assert!(shell.workspace_answer(&from, answer, cx));
        cx.notify();
    });
    cx.run_until_parked();
}

fn request(shell: &Entity<Shell>, cx: &mut VisualTestContext, scene: &mut Scenario) -> Call {
    shell.read_with(cx, |shell, _| scene.request(shell.fixture_link()).unwrap())
}

fn call_count(shell: &Entity<Shell>, cx: &mut VisualTestContext, scene: &mut Scenario) -> usize {
    shell.read_with(cx, |shell, _| {
        scene.transcript(shell.fixture_link()).unwrap().len()
    })
}

fn close(shell: &Entity<Shell>, cx: &mut VisualTestContext, scene: &mut Scenario) {
    shell.read_with(cx, |shell, _| scene.close(shell.fixture_link()).unwrap());
}

/// At the boundary, a real keystroke changes the query and owns exactly
/// one ask. No elapsed wall time or node account is involved.
fn last_millisecond(
    shell: &Entity<Shell>,
    cx: &mut VisualTestContext,
    scene: &mut Scenario,
    before: usize,
) {
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_millis(249));
    cx.run_until_parked();
    assert_eq!(call_count(shell, cx, scene), before);
    cx.executor().advance_clock(Duration::from_millis(1));
    cx.run_until_parked();
}

fn folders(paths: &[&str]) -> Outcome {
    Outcome::Ok(Reply::SuggestFolders(FolderSuggestions {
        folders: paths
            .iter()
            .map(|path| SuggestedFolder {
                path: (*path).into(),
                shown: (*path).to_owned(),
            })
            .collect(),
        more: false,
    }))
}

fn no_search() -> Outcome {
    Outcome::Err(WireError::new(ErrorCode::Conflict, "synthetic refusal"))
}

fn search_folders(call: Call, query: &str) {
    assert!(matches!(
        call,
        Call::SuggestFolders(ask) if ask.query.as_str() == query
            && ask.limit.map(SuggestionLimit::get) == Some(30)
    ));
}

fn search_repositories(call: Call, query: &str) {
    assert!(matches!(
        call,
        Call::SearchRepositories(ask) if ask.query.as_str() == query
            && ask.limit.get() == REPOSITORY_ROWS
    ));
    assert_eq!(REPOSITORY_ROWS, 30);
}

fn press_tab(cx: &mut VisualTestContext, digit: &str) {
    let modifier = if cfg!(target_os = "macos") {
        "cmd"
    } else {
        "ctrl"
    };
    cx.simulate_keystrokes(&format!("{modifier}-{digit}"));
    cx.run_until_parked();
}

fn replace_query(cx: &mut VisualTestContext, query: &str) {
    press_tab(cx, "a");
    cx.simulate_input(query);
    cx.run_until_parked();
}

#[gpui::test]
fn sidebar_folder_search_retains_rank_and_only_submits_a_chosen_or_typed_pending_row(
    cx: &mut TestAppContext,
) {
    let (shell, cx, mut scene) = setup(cx);
    open_from_sidebar(&shell, cx, &scene, PROJECT_DIRECTORY_PROTOCOL);
    assert!(shown(cx, "add-flow-empty"));
    assert_eq!(call_count(&shell, cx, &mut scene), 0);

    cx.simulate_input("code");
    last_millisecond(&shell, cx, &mut scene, 0);
    search_folders(request(&shell, cx, &mut scene), "code");
    answer(
        &shell,
        cx,
        &mut scene,
        folders(&["/home/me/z-code", "/home/me/a-code"]),
    );
    cx.simulate_input("-next");
    assert!(shown(cx, "add-flow-loading"));
    assert!(shown(cx, "add-flow-row-/home/me/z-code"));
    assert!(shown(cx, "add-flow-row-/home/me/a-code"));
    shell.read_with(cx, |shell, _| {
        assert_eq!(render::action_rows(shell).2, None);
    });
    cx.simulate_keystrokes("enter");
    assert_eq!(call_count(&shell, cx, &mut scene), 1);
    cx.simulate_keystrokes("up down up enter");
    assert!(matches!(
        request(&shell, cx, &mut scene),
        Call::AddProject(add) if add.path == std::path::Path::new("/home/me/a-code")
    ));
    assert!(shown(cx, "add-flow-progress"));
    cx.simulate_keystrokes("enter");
    assert_eq!(call_count(&shell, cx, &mut scene), 2);
    answer(&shell, cx, &mut scene, no_search());
    assert!(shown(cx, "add-flow-page-error"));

    cx.simulate_input("-failed");
    last_millisecond(&shell, cx, &mut scene, 2);
    search_folders(request(&shell, cx, &mut scene), "code-next-failed");
    answer(&shell, cx, &mut scene, no_search());
    assert!(shown(cx, "add-flow-query-error"));
    replace_query(cx, "/home/me/typed");
    assert!(shown(cx, "add-flow-loading"));
    assert!(!shown(cx, "add-flow-query-error"));
    cx.simulate_keystrokes("enter");
    assert!(matches!(
        request(&shell, cx, &mut scene),
        Call::AddProject(add) if add.path == std::path::Path::new("/home/me/typed")
    ));
    answer(&shell, cx, &mut scene, no_search());
    cx.simulate_keystrokes("escape");
    assert!(!shown(cx, "flow-sheet"));
    close(&shell, cx, &mut scene);
}

fn repository_list(access: ForgeAccess, paths: &[&str]) -> Outcome {
    Outcome::Ok(Reply::SearchRepositories(RepositoryList {
        access,
        repositories: paths
            .iter()
            .map(|path| Repository {
                path: path.parse().unwrap(),
                description: None,
                visibility: Visibility::Private,
                updated_at: chrono::DateTime::UNIX_EPOCH,
                clone_url: format!("git@github.com:{path}.git").parse().unwrap(),
            })
            .collect(),
    }))
}

fn ready_repositories(paths: &[&str]) -> Outcome {
    repository_list(ForgeAccess::Ready { login: None }, paths)
}

#[gpui::test]
fn sidebar_repository_tabs_keep_selection_and_clone_a_typed_url_while_searching(
    cx: &mut TestAppContext,
) {
    let (shell, cx, mut scene) = setup(cx);
    let protocol = REPOSITORY_SEARCH_PROTOCOL.max(PROJECT_DIRECTORY_PROTOCOL);
    open_from_sidebar(&shell, cx, &scene, protocol);
    press_tab(cx, "2");
    search_repositories(request(&shell, cx, &mut scene), "");
    assert!(shown(cx, "add-flow-loading"));
    answer(
        &shell,
        cx,
        &mut scene,
        ready_repositories(&["acme/widgets", "acme/widgets-alt"]),
    );

    cx.simulate_input("widget");
    assert!(shown(cx, "add-flow-row-repository:acme/widgets"));
    assert!(shown(cx, "add-flow-row-repository:acme/widgets-alt"));
    shell.read_with(cx, |shell, _| {
        assert_eq!(render::action_rows(shell).2, None);
    });
    cx.simulate_keystrokes("enter");
    last_millisecond(&shell, cx, &mut scene, 1);
    search_repositories(request(&shell, cx, &mut scene), "widget");
    answer(
        &shell,
        cx,
        &mut scene,
        repository_list(
            ForgeAccess::SignedOut {
                host: "github.com".parse().unwrap(),
                gh: GhState::SignedOut,
            },
            &[],
        ),
    );
    assert!(shown(cx, "add-flow-query-error"));
    replace_query(cx, "widgets");
    assert!(!shown(cx, "add-flow-query-error"));
    last_millisecond(&shell, cx, &mut scene, 2);
    search_repositories(request(&shell, cx, &mut scene), "widgets");
    answer(
        &shell,
        cx,
        &mut scene,
        ready_repositories(&["acme/widgets", "acme/widgets-alt"]),
    );
    cx.simulate_keystrokes("up");
    press_tab(cx, "1");
    press_tab(cx, "2");
    search_repositories(request(&shell, cx, &mut scene), "widgets");
    answer(
        &shell,
        cx,
        &mut scene,
        ready_repositories(&["acme/widgets-alt", "acme/widgets"]),
    );
    shell.read_with(cx, |shell, cx| {
        let sheet = &shell.areas.workspace.add_flow;
        assert_eq!(sheet.field.text(cx), "widgets");
        let (rows, _, active) = render::action_rows(shell);
        assert_eq!(
            active
                .and_then(|index| rows.get(index))
                .map(|row| row.id.as_str()),
            Some("repository:acme/widgets-alt")
        );
    });

    replace_query(cx, "git@github.com:acme/typed.git");
    assert!(shown(cx, "add-flow-loading"));
    cx.simulate_keystrokes("enter");
    assert!(matches!(
        request(&shell, cx, &mut scene),
        Call::CloneProject(ask) if ask.url.as_str() == "git@github.com:acme/typed.git"
    ));
    assert!(shown(cx, "add-flow-progress"));
    let cloning = call_count(&shell, cx, &mut scene);
    press_tab(cx, "1");
    assert!(shown(cx, "add-flow-progress"));
    assert_eq!(call_count(&shell, cx, &mut scene), cloning);
    cx.simulate_keystrokes("escape");
    assert!(!shown(cx, "flow-sheet"));
    answer(&shell, cx, &mut scene, no_search());
    assert!(!shown(cx, "flow-sheet"));
    close(&shell, cx, &mut scene);
}

/// Receive the genuine earlier result without letting it settle its page yet.
fn deferred(
    shell: &Entity<Shell>,
    cx: &mut VisualTestContext,
    scene: &mut Scenario,
    outcome: Outcome,
) -> (String, Answer) {
    shell.read_with(cx, |shell, _| {
        scene.reply(shell.fixture_link(), outcome).unwrap();
        workspace_answer(scene, shell)
    })
}

#[gpui::test]
fn sidebar_searches_reject_deferred_queries_and_answers_from_another_host(cx: &mut TestAppContext) {
    let (shell, cx, mut scene) = setup(cx);
    let protocol = REPOSITORY_SEARCH_PROTOCOL.max(PROJECT_DIRECTORY_PROTOCOL);
    open_from_sidebar(&shell, cx, &scene, protocol);
    cx.simulate_input("obsolete");
    last_millisecond(&shell, cx, &mut scene, 0);
    search_folders(request(&shell, cx, &mut scene), "obsolete");
    let (host, old_folder) = deferred(&shell, cx, &mut scene, folders(&["/home/me/wrong"]));
    replace_query(cx, "current");
    last_millisecond(&shell, cx, &mut scene, 1);
    search_folders(request(&shell, cx, &mut scene), "current");
    shell.update_in(cx, |shell, _window, cx| {
        let _draw = shell.workspace_answer(&host, old_folder, cx);
        let ticket = shell
            .areas
            .workspace
            .add_flow
            .open
            .as_ref()
            .unwrap()
            .search
            .unwrap();
        let _draw = shell.workspace_answer(
            "another-host",
            Answer::Folders {
                ticket,
                query: "current".to_owned(),
                result: Err(Problem::Unsent),
            },
            cx,
        );
        assert!(render::rows_of(shell).is_empty());
    });
    assert!(shown(cx, "add-flow-loading"));
    answer(&shell, cx, &mut scene, folders(&["/home/me/current"]));
    assert!(shown(cx, "add-flow-row-/home/me/current"));

    // Leaving the page cancels its new timer. The new method's initial
    // query is the only next call, and keeps its own request ticket.
    cx.simulate_input("-abandoned");
    press_tab(cx, "2");
    search_repositories(request(&shell, cx, &mut scene), "");
    let (host, old_repository) =
        deferred(&shell, cx, &mut scene, ready_repositories(&["acme/wrong"]));
    cx.simulate_input("current");
    last_millisecond(&shell, cx, &mut scene, 3);
    search_repositories(request(&shell, cx, &mut scene), "current");
    shell.update_in(cx, |shell, _window, cx| {
        let _draw = shell.workspace_answer(&host, old_repository, cx);
        let ticket = shell
            .areas
            .workspace
            .add_flow
            .open
            .as_ref()
            .unwrap()
            .search
            .unwrap();
        let _draw = shell.workspace_answer(
            "another-host",
            Answer::Repositories {
                ticket,
                query: "current".to_owned(),
                result: Err(Problem::Unsent),
            },
            cx,
        );
        assert!(render::rows_of(shell).is_empty());
    });
    assert!(shown(cx, "add-flow-loading"));
    answer(
        &shell,
        cx,
        &mut scene,
        ready_repositories(&["acme/current"]),
    );
    assert!(shown(cx, "add-flow-row-repository:acme/current"));
    assert!(!shown(cx, "add-flow-row-repository:acme/wrong"));
    close(&shell, cx, &mut scene);
}

#[gpui::test]
fn sidebar_clone_tab_keeps_typed_repository_choices_on_an_older_host(cx: &mut TestAppContext) {
    let (shell, cx, mut scene) = setup(cx);
    let oldest = REPOSITORY_SEARCH_PROTOCOL
        .min(PROJECT_DIRECTORY_PROTOCOL)
        .min(HOST_FOLDERS_PROTOCOL);
    let older = oldest.map(|version| ProtocolVersion::new(version.get().saturating_sub(1)));
    open_from_sidebar(&shell, cx, &scene, older);
    press_tab(cx, "2");
    assert!(shown(cx, "add-flow-empty"));
    cx.simulate_input("acme/widgets");
    cx.run_until_parked();
    cx.executor().advance_clock(PAUSE);
    cx.run_until_parked();
    shell.read_with(cx, |shell, _| {
        assert_eq!(page_id(shell), Some(PageId::GithubSearch));
        assert_eq!(render::rows_of(shell).len(), 2);
    });
    assert!(!shown(cx, "add-flow-loading"));
    assert_eq!(call_count(&shell, cx, &mut scene), 0);
    close(&shell, cx, &mut scene);
}
