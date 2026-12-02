//! Drive the first send from the reopened panel, using only a detached link.
use super::*;
use std::sync::Arc;
use vessel_app_link::{
    attachments::{Answer as FilesAnswer, CapabilityFailure, Files},
    creation::{Answer, Ask, FirstInput, Target as CreateTarget},
    sessions::Binding,
};
use vessel_app_view::{
    Agent,
    composer::tray::Origin,
    creation::{Failure, Stage},
    sessions::SessionAddress,
};
use vessel_proto::{Delivered, ErrorCode, HarnessKind, SessionInfo};

fn enable_agent(shell: &Entity<Shell>, cx: &mut VisualTestContext) {
    shell.update_in(cx, |shell, _window, _cx| {
        shell.fleet.machines[0].agents.push(Agent {
            harness: HarnessKind::Codex.into(),
            name: "Fixture adapter".into(),
            unavailable: None,
            not_installed: false,
        });
    });
}

fn press_send(shell: &Entity<Shell>, cx: &mut VisualTestContext, state: &mut Cold) -> Ask {
    let send = cx.debug_bounds("workspace-draft-send").unwrap();
    let panel = cx.debug_bounds("workspace-draft-panel").unwrap();
    let point = send.center();
    let viewport = cx.update(|window, cx| {
        let shell = shell.read(cx);
        let (reference, host, close) = shell
            .workspace_receipt_selection(window)
            .expect("the original workspace draft is still selected before Send");
        assert_eq!(
            (reference, host, close.tab()),
            (state.reference, state.host.clone(), state.tab)
        );
        assert!(
            shell
                .workspace_draft_admission(&reference.workspace_key(), reference.draft)
                .is_some()
        );
        assert_eq!(
            shell
                .workspace_draft_field(&reference.workspace_key(), reference.draft)
                .unwrap()
                .text(cx),
            "saved draft text"
        );
        assert!(shell.fleet.machines.iter().any(|machine| {
            machine.connection_context().as_ref() == Some(&state.request.context)
                && machine.agents.iter().any(Agent::available)
        }));
        window.viewport_size()
    });
    // Selector bounds are paint metadata; the real mouse events still have to
    // reach the button's hitbox and its click handler.
    cx.simulate_click(point, Modifiers::none());
    cx.run_until_parked();
    let next = state.commands.try_recv();
    let (down, up, activated) = shell.update(cx, |shell, _cx| shell.take_workspace_send_probe());
    let Ok(Command::Create(ask)) = next else {
        let refusal = shell.read_with(cx, |shell, _| {
            shell
                .workspace_send_refusal(state.reference)
                .map(str::to_owned)
        });
        panic!(
            "expected workspace Create: {next:?}; down={down}, up={up}, activated={activated}; refusal={refusal:?}; send={send:?}; panel={panel:?}; viewport={viewport:?}"
        );
    };
    assert_eq!(ask.source, DraftKey::from(state.reference));
    assert_eq!(ask.context, state.request.context);
    assert_eq!(ask.expected_node, state.reference.node);
    assert_eq!(ask.input, FirstInput::Deferred);
    ask
}

fn register(shell: &Entity<Shell>, cx: &mut VisualTestContext, ask: &Ask) -> SessionId {
    let CreateTarget::Workspace(request) = &ask.target else {
        panic!("the selected root must be proved by the node");
    };
    let vessel_proto::workspace::WorkspaceRoot::Project { project } = request.root else {
        panic!("the fixture registers an ordinary project root");
    };
    let session = SessionId::random();
    let info = SessionInfo::new(
        session,
        request
            .spec
            .as_ref()
            .clone()
            .with_place(vessel_proto::workspace::SessionPlace::Project { project, dir: None }),
        chrono::Utc::now(),
    );
    shell.update_in(cx, |shell, _window, cx| {
        shell.creation_answer(
            Answer::Registered {
                source: ask.source,
                ticket: ask.ticket,
                machine: ask.machine.clone(),
                node: ask.expected_node,
                context: ask.context.clone(),
                binding: Box::new(Binding::for_address(
                    ask.machine.clone(),
                    SessionAddress {
                        node: ask.expected_node,
                        session,
                    },
                )),
                session: Box::new(info),
            },
            cx,
        );
        shell.creation_answer(Answer::Complete(ask.source, ask.ticket), cx);
    });
    session
}

fn assert_registered_placement<'a>(
    ask: &'a Ask,
    state: &Cold,
) -> &'a vessel_proto::registry::CreateWorkspaceSession {
    let CreateTarget::Workspace(request) = &ask.target else {
        panic!("expected exact target")
    };
    let descriptor = &state.snapshot.workspaces[0];
    assert_eq!(
        (
            request.node,
            request.workspace,
            request.root,
            request.expected
        ),
        (
            state.reference.node,
            descriptor.id,
            descriptor.root(),
            descriptor.revision
        )
    );
    assert!(request.spec.cwd.is_none());
    assert!(request.spec.place.is_none());
    request
}

#[gpui::test]
fn reopened_workspace_send_settles_only_its_exact_created_session(app: &mut TestAppContext) {
    let (shell, cx, mut state) = fixture(app);
    enable_agent(&shell, cx);
    shell.update_in(cx, |shell, _window, _cx| {
        shell.fixture_enable_prompt_checkpoint();
    });
    open_session(&shell, cx, &mut state);
    deliver(&shell, cx, &state);
    assert!(
        !restore_trace_saved_layout(&mut state),
        "restore keeps the selected layout"
    );
    let ask = press_send(&shell, cx, &mut state);
    let request = assert_registered_placement(&ask, &state);
    let sibling = DraftKey::from(WorkspaceDraftRef {
        draft: DraftId::random(),
        ..state.reference
    });
    shell.update_in(cx, |shell, _window, cx| {
        shell.creation_answer(Answer::Complete(sibling, ask.ticket), cx);
        assert_eq!(
            shell.areas.composer.drafts.text(ask.source),
            "saved draft text"
        );
    });
    assert!(state.commands.try_recv().is_err());
    let session = register(&shell, cx, &ask);
    let Command::Files(Files::Prompt(prompt)) = state.commands.try_recv().unwrap() else {
        panic!("workspace send needs the exact registered session");
    };
    assert_eq!(
        (prompt.session, &prompt.connection),
        (session, &ask.context)
    );
    assert_eq!(prompt.text, "saved draft text");
    shell.update_in(cx, |shell, _window, cx| {
        let recovery = prompt.recovery.as_ref().expect("ordinary durable path");
        let source = recovery
            .workspace
            .as_ref()
            .expect("original workspace source");
        assert_eq!(source.target, state.reference);
        assert_eq!((&source.layout, source.tab), (&state.host, state.tab));
        assert_eq!(source.root, request.root);
        assert_eq!(source.revision, request.expected);
        assert_eq!(prompt.message, ask.message);
        assert_eq!(
            recovery.draft_at,
            shell
                .areas
                .composer
                .drafts
                .capture(ask.source, &prompt.text)
        );
        assert_eq!(shell.areas.composer.drafts.text(ask.source), prompt.text);
        assert!(shell.layout_tab_exists(&state.host, state.tab));
        shell.composer_answered(
            FilesAnswer::Submitted {
                prompt,
                result: Ok(Delivered::Started),
            },
            cx,
        );
    });
    cx.run_until_parked();
    shell.read_with(cx, |shell, _cx| {
        assert!(!shell.layout_tab_exists(&state.host, state.tab));
        assert!(shell.areas.composer.drafts.is_abandoned(ask.source));
        let binding = shell
            .areas
            .session
            .open
            .as_ref()
            .unwrap()
            .binding
            .as_ref()
            .unwrap();
        assert_eq!(
            (binding.address.session, binding.address.node),
            (session, ask.expected_node)
        );
    });
    assert!(
        std::iter::from_fn(|| state.commands.try_recv().ok()).any(|command| {
            matches!(command, Command::SessionAccess(Access::Follow(binding))
            if binding.address.session == session && binding.address.node == ask.expected_node)
        })
    );
}

#[gpui::test]
fn refused_workspace_start_retains_files_and_retries_only_the_created_chat(
    app: &mut TestAppContext,
) {
    let (shell, cx, mut state) = fixture(app);
    enable_agent(&shell, cx);
    let sibling = DraftKey::from(WorkspaceDraftRef {
        draft: DraftId::random(),
        ..state.reference
    });
    let source = DraftKey::from(state.reference);
    shell.update_in(cx, |shell, _window, _cx| {
        for target in [source, sibling] {
            let _item = shell
                .areas
                .composer
                .trays
                .tray(target)
                .add("keep.txt", 3, Origin::Pasted(Arc::from(*b"abc")))
                .unwrap();
        }
    });
    open_session(&shell, cx, &mut state);
    deliver(&shell, cx, &state);
    let first = press_send(&shell, cx, &mut state);
    shell.update_in(cx, |shell, _window, cx| {
        shell.creation_answer(
            Answer::Failed {
                source,
                ticket: first.ticket,
                stage: Stage::Resource,
                failure: Failure::Refused(ErrorCode::Conflict),
            },
            cx,
        );
        assert_retained(shell, state.reference, sibling);
    });
    cx.run_until_parked();
    let next = press_send(&shell, cx, &mut state);
    assert_ne!(first.ticket, next.ticket);
    let created = register(&shell, cx, &next);
    let Command::Files(Files::Capabilities(read)) = state.commands.try_recv().unwrap() else {
        panic!("file delivery needs the created session's capabilities");
    };
    shell.update_in(cx, |shell, _window, cx| {
        shell.composer_answered(
            FilesAnswer::Capabilities {
                ask: read,
                result: Err(CapabilityFailure::TimedOut),
            },
            cx,
        );
        assert_retained(shell, state.reference, sibling);
        assert_eq!(
            shell.areas.session.open.as_ref().unwrap().session,
            state.session
        );
    });
    cx.run_until_parked();
    let retry = press_send(&shell, cx, &mut state);
    assert_eq!(retry.ticket, next.ticket);
    assert_eq!(retry.message, next.message);
    assert!(matches!(retry.target, CreateTarget::Registered(session) if session == created));
}

#[gpui::test]
fn replacement_connection_cannot_consume_a_reopened_workspace_draft(app: &mut TestAppContext) {
    let (shell, cx, mut state) = fixture(app);
    enable_agent(&shell, cx);
    let source = DraftKey::from(state.reference);
    let sibling = DraftKey::from(WorkspaceDraftRef {
        draft: DraftId::random(),
        ..state.reference
    });
    shell.update_in(cx, |shell, _window, _cx| {
        for target in [source, sibling] {
            let _item = shell
                .areas
                .composer
                .trays
                .tray(target)
                .add("keep.txt", 3, Origin::Pasted(Arc::from(*b"abc")))
                .unwrap();
        }
    });
    open_session(&shell, cx, &mut state);
    deliver(&shell, cx, &state);
    let ask = press_send(&shell, cx, &mut state);
    let replacement = state
        .epochs
        .admit(MachineKey::from_book("fixture"), ask.expected_node)
        .unwrap();
    shell.update_in(cx, |shell, _window, _cx| {
        shell.fleet.machines[0].connection_epoch = Some(replacement.epoch());
    });
    let _created = register(&shell, cx, &ask);
    cx.run_until_parked();
    shell.read_with(cx, |shell, _cx| {
        assert_retained(shell, state.reference, sibling);
        assert!(shell.layout_tab_exists(&state.host, state.tab));
        assert_eq!(
            shell.areas.session.open.as_ref().unwrap().session,
            state.session
        );
    });
    assert!(
        std::iter::from_fn(|| state.commands.try_recv().ok()).all(|command| {
            !matches!(
                command,
                Command::Files(Files::Capabilities(_) | Files::Prompt(_))
                    | Command::SessionAccess(Access::Follow(_))
            )
        })
    );
}

fn assert_retained(shell: &Shell, reference: WorkspaceDraftRef, sibling: DraftKey) {
    let source = DraftKey::from(reference);
    assert_eq!(shell.areas.composer.drafts.text(source), "saved draft text");
    assert!(shell.composer_has_files(source));
    assert!(shell.composer_has_files(sibling));
}
