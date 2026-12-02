//! The actual failed-root row routes a click through the scoped Files owner.

use gpui::{AppContext as _, Entity, IntoElement, Modifiers, Render, TestAppContext};
use vessel_app_kit::Scheme;
use vessel_app_kit::ui::{Context, Window};
use vessel_app_link::{
    Event,
    testing::Scenario,
    workspace::{Answer, code_source::Request},
};
use vessel_app_view::machine_book::Name;
use vessel_app_view::workspace::file_tree::Listing;
use vessel_proto::workspace::{DirEntry, DirListing, EntryKind, ListDir, RelPath, WorkspaceRoot};
use vessel_proto::{Call, ErrorCode, Outcome, Reply, WireError};

use super::super::{Tab, source_tests};
use super::{Shell, Tokens, tree_row};

struct Probe(Entity<Shell>);

impl Render for Probe {
    fn render(&mut self, _: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        self.0.update(cx, |shell, cx| {
            tree_row(shell, 0, &Tokens::of(Scheme::Dark), cx)
        })
    }
}

fn listing() -> DirListing {
    DirListing {
        entries: vec![DirEntry {
            name: "recovered.txt".to_owned(),
            kind: EntryKind::File,
            size: None,
            ignored: false,
        }],
        more: false,
    }
}

fn initial_failure(
    scene: &mut Scenario,
    shell: &mut Shell,
    cx: &mut Context<'_, Shell>,
) -> ListDir {
    shell.read_folder(&RelPath::root());
    let Call::ListDir(ask) = scene.request(shell.fixture_link()).unwrap() else {
        panic!("expected the original root listing request");
    };
    scene
        .reply(
            shell.fixture_link(),
            Outcome::Err(WireError::new(
                ErrorCode::Unavailable,
                "fixture listing failed",
            )),
        )
        .unwrap();
    for _ in 0..32 {
        if let Event::Workspace { machine, answer } = scene.event(shell.fixture_link()).unwrap()
            && matches!(&answer, Answer::Listed { .. })
        {
            assert!(shell.workspace_answer(&machine, answer, cx));
            return ask;
        }
    }
    panic!("expected the original listing failure");
}

fn deliver_retry(scene: &mut Scenario, shell: &mut Shell) {
    scene
        .reply(shell.fixture_link(), Outcome::Ok(Reply::ListDir(listing())))
        .unwrap();
    for _ in 0..32 {
        if let Event::CodeSource(answer) = scene.event(shell.fixture_link()).unwrap()
            && matches!(answer.request(), Request::FolderRetry { .. })
        {
            shell.code_source_answer(*answer);
            return;
        }
    }
    panic!("expected the scoped root retry answer");
}

#[gpui::test]
fn files_root_listing_retry_click_reloads_the_original_workspace(cx: &mut TestAppContext) {
    crate::shell::language_tests::init(cx);
    let (link, mut scene) = Scenario::start(&Name::parse("fixture").unwrap()).unwrap();
    let (probe, cx) = cx.add_window_view(move |window, cx| {
        Probe(cx.new(|cx| Shell::with_test_link(window, cx, link)))
    });
    let shell = probe.read_with(cx, |probe, _| probe.0.clone());
    let ask = shell.update(cx, |shell, cx| {
        let (session, project) = source_tests::prepare(shell, &scene.context());
        source_tests::root(&mut scene, shell, session, project);
        source_tests::ready(&mut scene, shell);
        shell.areas.workspace.code.tab = Tab::Files;
        let ask = initial_failure(&mut scene, shell, cx);
        assert_eq!(ask.root, WorkspaceRoot::Project { project });
        assert!(ask.dir.is_root());
        let panel = &mut shell.areas.workspace.code;
        let (scope, _) = panel.scoped_root_origin().unwrap();
        let other_acquisition = panel.tickets.issue().unwrap();
        shell.retry_root_folder(&scope, other_acquisition, cx);
        assert!(
            shell
                .areas
                .workspace
                .code
                .files
                .actions
                .root_retry
                .is_none()
        );
        ask
    });
    probe.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();

    let button = cx.debug_bounds("code-root-list-retry").unwrap();
    cx.simulate_click(button.center(), Modifiers::default());
    shell.update(cx, |shell, cx| {
        assert!(matches!(
            scene.request(shell.fixture_link()).unwrap(), Call::ListDir(actual) if actual == ask
        ));
        assert!(shell.workspace_answer(
            "fixture",
            Answer::Listed {
                ask: ask.clone(),
                result: Ok(listing()),
            },
            cx
        ));
        assert_eq!(
            shell.areas.workspace.code.files.listings.get(&ask.dir),
            Some(&Listing::Loading)
        );
        deliver_retry(&mut scene, shell);
        assert_eq!(
            shell.areas.workspace.code.files.listings.get(&ask.dir),
            Some(&Listing::Listed(listing())),
        );
        scene.close(shell.fixture_link()).unwrap();
    });
    probe.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    assert!(cx.debug_bounds("code-root-list-retry").is_none());
}
