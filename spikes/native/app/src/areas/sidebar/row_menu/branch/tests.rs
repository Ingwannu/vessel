//! Framed responses reach the real row action and GPUI clipboard.
use super::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use vessel_app_kit::ui::{point, px};
use vessel_app_link::{
    Event,
    testing::{Reconnect, Scenario},
};
use vessel_app_view::{Attention, Phrase, board::CardDetail, machine_book::Name};
use vessel_proto::workspace::{BranchName, GitStatus};
use vessel_proto::{Call, Outcome, ProjectId, Reply, SessionId, WorktreeId};

const MAX_EVENTS: usize = 32;

fn setup(
    cx: &mut TestAppContext,
) -> Result<(Entity<Shell>, &mut VisualTestContext, Scenario), String> {
    crate::shell::language_tests::init(cx);
    let name = Name::parse("fixture")
        .map_err(|error| format!("invalid branch-copy fixture machine: {error:?}"))?;
    let (link, scene) = Scenario::start(&name)
        .map_err(|error| format!("cannot start branch-copy fixture: {error}"))?;
    let (shell, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    Ok((shell, cx, scene))
}

fn machine(context: &ConnectionContext) -> Machine {
    let mut machine = Machine::unreachable(context.machine().as_str().to_owned(), "fixture");
    machine.node = Some(context.node());
    machine.connection_epoch = Some(context.epoch());
    machine.protocol = Some(vessel_app_view::session::CONVERSATION_PROTOCOL);
    machine
}

fn card(worktree: Option<WorktreeId>, project: ProjectId) -> Card {
    Card {
        session: SessionId::random(),
        machine: "fixture".to_owned(),
        title: "fixture".to_owned(),
        agent: "fixture".to_owned(),
        structured: true,
        live: true,
        lane: None,
        phrase: Phrase::Starting,
        attention: Attention::AtRest,
        at: chrono::DateTime::UNIX_EPOCH,
        detail: CardDetail {
            cwd: Some("/fixture/shared".to_owned()),
            branch: Some("stale-launch-branch".to_owned()),
            project: Some(project),
            worktree,
            ..CardDetail::default()
        },
    }
}

fn reply(
    shell: &Shell,
    scene: &mut Scenario,
    root: WorkspaceRoot,
    name: Option<&str>,
) -> Result<Answer, String> {
    let link = shell.fixture_link();
    let request = scene
        .request(link)
        .map_err(|error| format!("cannot read the fixture's git.status request: {error}"))?;
    let Call::GitStatus(ask) = request else {
        return Err("branch copy did not request git.status".to_owned());
    };
    if ask.root != root {
        return Err(format!(
            "branch copy requested git.status for {:?}, expected {root:?}",
            ask.root
        ));
    }
    let branch = name
        .map(str::parse::<BranchName>)
        .transpose()
        .map_err(|error| format!("invalid branch name in the fixture: {error}"))?;
    let status = GitStatus {
        branch,
        head: None,
        upstream: None,
        base: None,
        operation: None,
        files: Vec::new(),
        more: false,
        origin: None,
    };
    scene
        .reply(link, Outcome::Ok(Reply::GitStatus(status)))
        .map_err(|error| format!("cannot send the fixture's git.status reply: {error}"))?;
    for _ in 0..MAX_EVENTS {
        let event = scene
            .event(link)
            .map_err(|error| format!("cannot read the fixture's branch event: {error}"))?;
        if let Event::CodeSource(answer) = event {
            return Ok(*answer);
        }
    }
    Err(format!(
        "branch copy did not deliver a framed reply within {MAX_EVENTS} events"
    ))
}

#[gpui::test]
fn sidebar_copy_branch_reads_typed_checkout_and_skips_detached_head(cx: &mut TestAppContext) {
    let fixture = setup(cx);
    assert!(
        fixture.is_ok(),
        "branch-copy setup failed: {:?}",
        fixture.as_ref().err()
    );
    let Ok((shell, cx, mut scene)) = fixture else {
        return;
    };
    let completed = shell.update_in(cx, |shell, window, cx| {
        shell.fleet.machines = vec![machine(&scene.context())];
        let project = ProjectId::random();
        let worktree = WorktreeId::random();
        let worktree_row = card(Some(worktree), project);
        let project_row = card(None, project);
        let at = point(px(40.0), px(120.0));

        shell.row_menu_open(&worktree_row, at, window, cx);
        // The shared row menu offers Copy branch after Copy path.
        shell.row_menu_chose(1, window, cx);
        let answer = reply(
            shell,
            &mut scene,
            WorkspaceRoot::Worktree { worktree },
            Some("topic/current"),
        )?;
        shell.workspace_source_answer(answer, cx);
        assert_eq!(
            shell.areas.toasts.shown().map(|toast| toast.tone),
            Some(ToastTone::Copied)
        );

        // The same displayed path does not substitute for the other row's root.
        shell.row_menu_open(&project_row, at, window, cx);
        shell.row_menu_chose(1, window, cx);
        let answer = reply(shell, &mut scene, WorkspaceRoot::Project { project }, None)?;
        shell.workspace_source_answer(answer, cx);
        assert_eq!(
            shell.areas.toasts.shown().map(|toast| toast.tone),
            Some(ToastTone::Info)
        );
        scene
            .close(shell.fixture_link())
            .map_err(|error| format!("cannot close branch-copy fixture: {error}"))
    });
    assert_eq!(completed, Ok(()));
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("topic/current"));
}

#[gpui::test]
fn sidebar_copy_branch_ignores_retired_owner_and_older_click(cx: &mut TestAppContext) {
    let fixture = setup(cx);
    assert!(
        fixture.is_ok(),
        "branch-copy setup failed: {:?}",
        fixture.as_ref().err()
    );
    let Ok((shell, cx, mut scene)) = fixture else {
        return;
    };
    let completed = shell.update_in(cx, |shell, window, cx| {
        cx.write_to_clipboard(ClipboardItem::new_string("original clipboard".to_owned()));
        let original = scene.context();
        shell.fleet.machines = vec![machine(&original)];
        let project = ProjectId::random();
        let row = card(None, project);
        let root = WorkspaceRoot::Project { project };
        let at = point(px(40.0), px(120.0));

        shell.row_menu_open(&row, at, window, cx);
        shell.row_menu_chose(1, window, cx);
        let first = reply(shell, &mut scene, root, Some("first-click"))?;
        assert!(first.is_current());
        shell.row_menu_open(&row, at, window, cx);
        shell.row_menu_chose(1, window, cx);
        let second = reply(shell, &mut scene, root, Some("second-click"))?;
        shell.workspace_source_answer(first, cx);
        assert!(shell.areas.toasts.shown().is_none());

        // Even while the rendered Fleet snapshot lags, the original lease
        // cannot deliver a clipboard write after this alias names another node.
        let replacement = scene
            .reconnect(shell.fixture_link(), Reconnect::DifferentNode)
            .map_err(|error| format!("cannot replace the fixture's connection: {error}"))?;
        assert_ne!(replacement.node(), original.node());
        assert!(!second.is_current());
        shell.workspace_source_answer(second, cx);
        scene
            .close(shell.fixture_link())
            .map_err(|error| format!("cannot close branch-copy fixture: {error}"))
    });
    assert_eq!(completed, Ok(()));
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("original clipboard"));
}
