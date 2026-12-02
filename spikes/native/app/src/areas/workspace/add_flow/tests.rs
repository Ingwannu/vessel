//! The Add project sheet through the real link (`Scenario`): the machine's
//! folders asked once per pause, for the latest key, and kept with their
//! machine and text; a folder chosen is added; an older machine is not
//! asked and gets no New directory; a refusal is said on its page; a
//! success closes the sheet and moves on; a language change keeps the
//! field; Browse is offered on this computer's machine only and adds the
//! folder its chooser picks. The GitHub page searches its machine and
//! keeps typed rows while it searches and under an error.
mod interaction;

use super::*;
use gpui::TestAppContext;
use vessel_app_link::Event;
use vessel_app_link::testing::Scenario;
use vessel_app_link::workspace::{Answer, Form};
use vessel_app_view::machine_book::Name;
use vessel_app_view::workspace::host_folders::{FOLDERS, PAUSE};
use vessel_app_view::workspace::problem::Problem;
use vessel_proto::workspace::host_folders::FolderSuggestions;
use vessel_proto::workspace::host_folders::{HOST_FOLDERS_PROTOCOL, SuggestedFolder};
use vessel_proto::workspace::suggestions::SuggestionLimit;
use vessel_proto::{Call, Outcome, Reply};

mod directory;

fn setup(cx: &mut TestAppContext) -> (gpui::Entity<Shell>, &mut gpui::VisualTestContext, Scenario) {
    crate::shell::language_tests::init(cx);
    let (link, scene) = Scenario::start(&Name::parse("fixture").unwrap()).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| {
        let mut shell = Shell::with_test_link(window, cx, link);
        assert!(shell.fixture_hide_sidebar_usage().is_some());
        shell
    });
    (shell, cx, scene)
}

/// The fixture's machine in the book, online, speaking `protocol`; its
/// name.
fn machine(shell: &mut Shell, scene: &Scenario, protocol: Option<ProtocolVersion>) -> String {
    let context = scene.context();
    let name = context.machine().as_str().to_owned();
    let mut machine = vessel_app_view::Machine::unreachable(name.clone(), "fixture");
    machine.reach = vessel_app_view::Reach::Online;
    machine.node = Some(context.node());
    machine.connection_epoch = Some(context.epoch());
    machine.protocol = protocol;
    shell.fleet.machines = vec![machine];
    name
}

fn workspace_answer(scene: &mut Scenario, shell: &Shell) -> (String, Answer) {
    const MAX_EVENTS: usize = 32;
    for _ in 0..MAX_EVENTS {
        if let Event::Workspace { machine, answer } = scene.event(shell.fixture_link()).unwrap() {
            return (machine, answer);
        }
    }
    panic!("expected bounded workspace event");
}

fn type_keys(shell: &gpui::Entity<Shell>, cx: &mut gpui::VisualTestContext, keys: &[&str]) {
    for key in keys {
        let key = (*key).to_owned();
        shell.update_in(cx, |shell, window, cx| {
            shell
                .areas
                .workspace
                .add_flow
                .field
                .set_text(&key, window, cx);
            shell.add_flow_typed(key, cx);
        });
    }
    cx.executor().advance_clock(PAUSE);
    cx.run_until_parked();
}

fn page_id(shell: &Shell) -> Option<PageId> {
    shell
        .areas
        .workspace
        .add_flow
        .open
        .as_ref()
        .map(|open| open.flow.page().kind.id())
}

#[gpui::test]
fn folders_are_asked_for_the_latest_key_kept_with_their_machine_and_added(cx: &mut TestAppContext) {
    let (shell, cx, mut scene) = setup(cx);
    let name = shell.update_in(cx, |shell, window, cx| {
        let name = machine(shell, &scene, PROJECT_DIRECTORY_PROTOCOL);
        shell.open_add_flow_methods(None, window, cx);
        // One machine: its methods first, no machine page.
        assert_eq!(page_id(shell), Some(PageId::Method));
        shell.add_flow_choose(RowAction::Method(Method::DirectorySearch), window, cx);
        assert_eq!(page_id(shell), Some(PageId::DirectorySearch));
        name
    });
    // The page's first ask (the empty field) is answered first.
    shell.update_in(cx, |shell, _window, _cx| {
        let first = scene.request(shell.fixture_link());
        assert!(
            matches!(&first, Ok(Call::SuggestFolders(ask)) if ask.query.as_str().is_empty()),
            "{first:?}"
        );
        scene
            .reply(
                shell.fixture_link(),
                Outcome::Ok(Reply::SuggestFolders(FolderSuggestions {
                    folders: Vec::new(),
                    more: false,
                })),
            )
            .unwrap();
        let _first = workspace_answer(&mut scene, shell);
    });
    type_keys(&shell, cx, &["co", "code"]);
    shell.update_in(cx, |shell, window, cx| {
        let asked = scene.request(shell.fixture_link());
        assert!(
            matches!(&asked, Ok(Call::SuggestFolders(ask)) if ask.query.as_str() == "code" && ask.limit.map(SuggestionLimit::get) == Some(FOLDERS)),
            "{asked:?}"
        );
        let found = FolderSuggestions {
            folders: vec![SuggestedFolder {
                path: "/home/me/code".into(),
                shown: "~/code".to_owned(),
            }],
            more: false,
        };
        scene
            .reply(shell.fixture_link(), Outcome::Ok(Reply::SuggestFolders(found)))
            .unwrap();
        let (from, answer) = workspace_answer(&mut scene, shell);
        assert_eq!(from, name);
        assert!(shell.workspace_answer(&from, answer, cx));
        let rows = render::rows_of(shell);
        assert_eq!(rows.first().map(|row| &row.action), Some(&RowAction::AddPath("/home/me/code".to_owned())));
        // A reply for another machine or for the prior search leaves the
        // current results available, including the row selected by Enter.
        shell.add_flow_folders(
            "elsewhere",
            "code",
            ProjectFlowTicket::default(),
            Ok(FolderSuggestions {
                folders: Vec::new(),
                more: false,
            }),
        );
        shell.add_flow_folders(&from, "co", ProjectFlowTicket::default(), Err(Problem::Unsent));
        assert_eq!(render::rows_of(shell), rows);
        let open = shell.areas.workspace.add_flow.open.as_ref().unwrap();
        assert!(!search_loading(shell, open));
        // Enter adds the active folder.
        shell.add_flow_key(CommandKey::Enter, window, cx);
        assert!(shell.areas.workspace.add_flow.open.as_ref().unwrap().flow.page().submitting);
        assert!(
            matches!(scene.request(shell.fixture_link()).unwrap(), Call::AddProject(add) if add.path == std::path::Path::new("/home/me/code"))
        );
        let asked = scene
            .transcript(shell.fixture_link())
            .unwrap()
            .iter()
            .filter(|call| matches!(call, Call::SuggestFolders(_)))
            .count();
        assert_eq!(asked, 2, "the empty field, then only the latest key");
        scene.close(shell.fixture_link()).unwrap();
    });
}

fn search_loading(shell: &Shell, open: &Open) -> bool {
    render::loading(shell, open)
}

#[gpui::test]
fn an_older_machine_is_not_asked_and_cannot_make_a_directory(cx: &mut TestAppContext) {
    let (shell, cx, mut scene) = setup(cx);
    shell.update_in(cx, |shell, window, cx| {
        let older =
            HOST_FOLDERS_PROTOCOL.map(|needs| ProtocolVersion::new(needs.get().saturating_sub(1)));
        let _name = machine(shell, &scene, older);
        shell.open_add_flow_methods(None, window, cx);
        let rows = render::rows_of(shell);
        let directory = rows
            .iter()
            .find(|row| row.action == RowAction::Method(Method::NewDirectory));
        assert!(directory.is_some_and(|row| row.disabled));
        assert!(
            !rows
                .iter()
                .any(|row| row.action == RowAction::Method(Method::Browse))
        );
        shell.add_flow_choose(RowAction::Method(Method::DirectorySearch), window, cx);
    });
    type_keys(&shell, cx, &["code"]);
    shell.update_in(cx, |shell, _window, _cx| {
        let calls = scene.transcript(shell.fixture_link()).unwrap();
        assert!(
            !calls
                .iter()
                .any(|call| matches!(call, Call::SuggestFolders(_)))
        );
        scene.close(shell.fixture_link()).unwrap();
    });
}

#[gpui::test]
fn a_refusal_stays_on_its_page_and_a_success_moves_on(cx: &mut TestAppContext) {
    let (shell, cx, mut scene) = setup(cx);
    shell.update_in(cx, |shell, window, cx| {
        let name = machine(shell, &scene, PROJECT_DIRECTORY_PROTOCOL);
        shell.open_add_flow_methods(Some(name.clone()), window, cx);
        shell.add_flow_choose(RowAction::Method(Method::NewDirectory), window, cx);
        shell.add_flow_choose(RowAction::Parent("~/code".to_owned()), window, cx);
        assert_eq!(page_id(shell), Some(PageId::NewDirectoryName));
        // Paseo's check before asking.
        shell.add_flow_key(CommandKey::Enter, window, cx);
        let error = |shell: &Shell| {
            shell
                .areas
                .workspace
                .add_flow
                .open
                .as_ref()
                .and_then(|open| open.flow.page().error.clone())
        };
        assert_eq!(error(shell).as_deref(), Some("Enter a directory name"));
        shell
            .areas
            .workspace
            .add_flow
            .field
            .set_text("sketch", window, cx);
        shell.add_flow_typed("sketch".to_owned(), cx);
        shell.add_flow_key(CommandKey::Enter, window, cx);
        assert!(
            shell
                .areas
                .workspace
                .add_flow
                .open
                .as_ref()
                .unwrap()
                .flow
                .page()
                .submitting
        );
        shell.took_project(&name, None, Form::Directory, Err(Problem::Unsent), cx);
        assert!(error(shell).is_some());
        assert_eq!(page_id(shell), Some(PageId::NewDirectoryName));
        scene.close(shell.fixture_link()).unwrap();
    });
}

#[gpui::test]
fn a_language_change_keeps_the_field(cx: &mut TestAppContext) {
    crate::shell::language_tests::init(cx);
    crate::shell::language_tests::preserves(
        cx,
        |shell, window, cx| {
            shell.open_add_flow_methods(None, window, cx);
        },
        |shell| &shell.areas.workspace.add_flow.field,
        |shell| assert!(shell.areas.workspace.add_flow.is_open()),
    );
}

#[gpui::test]
fn github_repositories_are_searched_kept_with_their_text_and_typed_rows_stay(
    cx: &mut TestAppContext,
) {
    use vessel_app_view::workspace::add_flow::repositories::{REPOSITORY_ROWS, SearchError};
    use vessel_app_view::workspace::add_flow::rows::RowNote;
    use vessel_proto::forge::{
        ForgeAccess, GhState, REPOSITORY_SEARCH_PROTOCOL, Repository, RepositoryList, Visibility,
    };
    let (shell, cx, mut scene) = setup(cx);
    let name = shell.update_in(cx, |shell, window, cx| {
        let name = machine(shell, &scene, REPOSITORY_SEARCH_PROTOCOL);
        shell.open_add_flow_methods(None, window, cx);
        shell.add_flow_choose(RowAction::Method(Method::Github), window, cx);
        assert_eq!(page_id(shell), Some(PageId::GithubSearch));
        name
    });
    // The empty field lists the account's repositories, 30 of them.
    shell.update_in(cx, |shell, _window, cx| {
        let first = scene.request(shell.fixture_link());
        assert!(
            matches!(&first, Ok(Call::SearchRepositories(ask)) if ask.query.as_str().is_empty() && ask.limit.get() == REPOSITORY_ROWS),
            "{first:?}"
        );
        let open = shell.areas.workspace.add_flow.open.as_ref().unwrap();
        assert!(repositories::shown(open).loading, "asked, not answered");
        let found = RepositoryList {
            access: ForgeAccess::Ready { login: None },
            repositories: vec![Repository {
                path: "acme/widgets".parse().unwrap(),
                description: Some("The widgets".parse().unwrap()),
                visibility: Visibility::Private,
                updated_at: chrono::DateTime::UNIX_EPOCH,
                clone_url: "git@github.com:acme/widgets.git".parse().unwrap(),
            }],
        };
        scene
            .reply(shell.fixture_link(), Outcome::Ok(Reply::SearchRepositories(found)))
            .unwrap();
        let (from, answer) = workspace_answer(&mut scene, shell);
        assert_eq!(from, name);
        assert!(shell.workspace_answer(&from, answer, cx));
        let rows = render::rows_of(shell);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, "repository:acme/widgets");
        assert_eq!(rows[0].note, Some(RowNote::Text("The widgets".to_owned())));
    });
    // Typed text searches again; under a signed-out answer the typed rows
    // stay and the page says why (Paseo's rule).
    type_keys(&shell, cx, &["acme/gad", "acme/gadgets"]);
    shell.update_in(cx, |shell, _window, cx| {
        let asked = scene.request(shell.fixture_link());
        assert!(
            matches!(&asked, Ok(Call::SearchRepositories(ask)) if ask.query.as_str() == "acme/gadgets"),
            "{asked:?}"
        );
        let open = shell.areas.workspace.add_flow.open.as_ref().unwrap();
        assert!(repositories::shown(open).loading);
        let pending = render::rows_of(shell);
        let ids: Vec<_> = pending.iter().map(|row| row.id.as_str()).collect();
        assert_eq!(
            ids,
            ["manual:https:acme/gadgets", "manual:ssh:acme/gadgets", "repository:acme/widgets"],
            "typed choices precede the retained same-host result",
        );
        let refused = RepositoryList {
            access: ForgeAccess::SignedOut {
                host: "github.com".parse().unwrap(),
                gh: GhState::Missing,
            },
            repositories: Vec::new(),
        };
        scene
            .reply(shell.fixture_link(), Outcome::Ok(Reply::SearchRepositories(refused)))
            .unwrap();
        let (from, answer) = workspace_answer(&mut scene, shell);
        assert!(shell.workspace_answer(&from, answer, cx));
        let open = shell.areas.workspace.add_flow.open.as_ref().unwrap();
        assert_eq!(repositories::shown(open).error, Some(SearchError::GhMissing));
        assert_eq!(render::rows_of(shell).len(), 2, "typed rows under the error");
        // Asks answer in the order they finish: an older text's late
        // answer is dropped and the current one stays (the app reviewer's
        // R3), for this machine or another.
        shell.add_flow_repositories(&from, "acme/gad", ProjectFlowTicket::default(), Err(Problem::Unsent));
        shell.add_flow_repositories("elsewhere", "acme/gadgets", ProjectFlowTicket::default(), Err(Problem::Unsent));
        let open = shell.areas.workspace.add_flow.open.as_ref().unwrap();
        assert_eq!(repositories::shown(open).error, Some(SearchError::GhMissing));
        assert_eq!(render::rows_of(shell).len(), 2);
        scene.close(shell.fixture_link()).unwrap();
    });
}

#[gpui::test]
fn an_older_machine_is_not_searched(cx: &mut TestAppContext) {
    let (shell, cx, mut scene) = setup(cx);
    shell.update_in(cx, |shell, window, cx| {
        let older = vessel_proto::forge::REPOSITORY_SEARCH_PROTOCOL
            .map(|needs| ProtocolVersion::new(needs.get().saturating_sub(1)));
        let _name = machine(shell, &scene, older);
        shell.open_add_flow_methods(None, window, cx);
        shell.add_flow_choose(RowAction::Method(Method::Github), window, cx);
        assert_eq!(page_id(shell), Some(PageId::GithubSearch));
    });
    type_keys(&shell, cx, &["acme/widgets"]);
    shell.update_in(cx, |shell, _window, _cx| {
        let open = shell.areas.workspace.add_flow.open.as_ref().unwrap();
        assert_eq!(
            repositories::shown(open),
            vessel_app_view::workspace::add_flow::repositories::Searched::default(),
            "not asked: no loading, no error"
        );
        assert_eq!(render::rows_of(shell).len(), 2, "the typed rows only");
        let calls = scene.transcript(shell.fixture_link()).unwrap();
        assert!(
            !calls
                .iter()
                .any(|call| matches!(call, Call::SearchRepositories(_)))
        );
        scene.close(shell.fixture_link()).unwrap();
    });
}

fn method_error(shell: &Shell) -> Option<String> {
    shell
        .areas
        .workspace
        .add_flow
        .open
        .as_ref()
        .and_then(|open| open.flow.page().error.clone())
}

#[gpui::test]
fn browse_is_offered_on_this_computer_and_adds_the_folder_picked(cx: &mut TestAppContext) {
    let (shell, cx, mut scene) = setup(cx);
    let name = interaction::open_from_projects_settings(&shell, cx, &scene);
    shell.update_in(cx, |shell, _window, cx| {
        assert_eq!(page_id(shell), Some(PageId::DirectorySearch));
        shell.add_flow_this_computer(vec![NodeId::random()], cx);
    });
    assert!(!interaction::shown(cx, "add-flow-browse"));
    shell.update_in(cx, |shell, _window, cx| {
        shell.add_flow_this_computer(vec![scene.context().node()], cx);
    });
    interaction::click(cx, "add-flow-browse");
    assert!(cx.did_prompt_for_paths());
    cx.simulate_path_prompt_response(|options| {
        assert!(options.directories && !options.files && !options.multiple);
        None
    });
    cx.run_until_parked();
    shell.read_with(cx, |shell, _| assert_eq!(method_error(shell), None));

    interaction::click(cx, "add-flow-browse");
    cx.simulate_path_prompt_response(|_options| Some(Vec::new()));
    cx.run_until_parked();
    shell.read_with(cx, |shell, _| {
        assert_eq!(
            method_error(shell).as_deref(),
            Some("Unable to browse for a directory")
        );
    });
    interaction::click(cx, "add-flow-browse");
    interaction::click(cx, "add-flow-browse");
    cx.simulate_path_prompt_response(|_options| Some(vec!["/home/me/sketch".into()]));
    cx.run_until_parked();
    assert!(!cx.did_prompt_for_paths());
    shell.update_in(cx, |shell, _window, cx| {
        let open = shell.areas.workspace.add_flow.open.as_ref().unwrap();
        assert!(open.flow.page().submitting);
        assert_eq!(open.flow.page().error, None);
        assert!(
            matches!(scene.request(shell.fixture_link()).unwrap(), Call::AddProject(add) if add.path == std::path::Path::new("/home/me/sketch"))
        );
        shell.took_project(&name, open.submission, Form::Folder, Err(Problem::Unsent), cx);
        assert_eq!(page_id(shell), Some(PageId::DirectorySearch));
        assert_eq!(method_error(shell).as_deref(), Some("Unable to add project"));
        let added = scene
            .transcript(shell.fixture_link())
            .unwrap()
            .iter()
            .filter(|call| matches!(call, Call::AddProject(_)))
            .count();
        assert_eq!(added, 1, "the cancel and the empty pick asked nothing");
        scene.close(shell.fixture_link()).unwrap();
    });
}
