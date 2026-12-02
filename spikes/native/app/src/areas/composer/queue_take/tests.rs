use super::*;
use crate::areas::session::Open;
use crate::shell::language_tests;
use gpui::TestAppContext;
use vessel_app_link::testing::Scenario;
use vessel_app_link::{ActFailed, Acted};
use vessel_proto::{AttachmentId, AttachmentKind, AttachmentRef, Creator, ErrorCode, QueueEntryId};

#[test]
fn queue_take_debug_omits_pending_text_carried_attachments_and_drafts() {
    let session = SessionId::random();
    let takes = QueueTakes {
        pending: HashMap::from([(
            session,
            Pending {
                machine: "fixture".to_owned(),
                prompt: QueuedPrompt {
                    id: QueueEntryId::random(),
                    content: vec![ContentBlock::Text {
                        text: "pending-text-fixture".to_owned(),
                    }],
                    queued_at: chrono::DateTime::UNIX_EPOCH,
                    revision: 7,
                    by: Creator::Owner,
                },
            },
        )]),
        carried: HashMap::from([(
            session,
            vec![Arc::new(ContentBlock::Attachment {
                attachment: AttachmentRef {
                    id: AttachmentId::random(),
                    name: "carried-attachment-fixture.txt".parse().unwrap(),
                    kind: AttachmentKind::File,
                    mime: "text/plain".parse().unwrap(),
                    size: 3,
                },
            })],
        )]),
        large_drafts: HashMap::from([(session, "retained-draft-fixture".to_owned())]),
    };
    assert_eq!(format!("{takes:?}"), "QueueTakes { .. }");
}

#[test]
fn a_taken_prompt_keeps_its_nontext_blocks_and_text_typed_while_waiting() {
    let reference = ContentBlock::ResourceLink {
        uri: "fixture://queued".to_owned(),
        name: "note".to_owned(),
    };
    let (text, blocks) = split(&[
        ContentBlock::Text {
            text: "queued".to_owned(),
        },
        reference.clone(),
    ]);
    assert_eq!(text, "queued");
    assert_eq!(blocks, vec![reference]);
    assert_eq!(merge_text("typed".to_owned(), &text), "typed\n\nqueued");
}

#[gpui::test]
fn conflict_preserves_draft_and_success_restores_text_and_blocks(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (shell, cx) = cx.add_window_view(Shell::without_io);
    shell.update_in(cx, |shell, _window, cx| {
        let session = SessionId::random();
        let key = DraftKey::Session { session };
        let machine = "fixture".to_owned();
        let carried = ContentBlock::ResourceLink {
            uri: "fixture://queued".to_owned(),
            name: "note".to_owned(),
        };
        let prompt = QueuedPrompt {
            id: QueueEntryId::random(),
            content: vec![
                ContentBlock::Text {
                    text: "queued".to_owned(),
                },
                carried.clone(),
            ],
            queued_at: chrono::Utc::now(),
            revision: 2,
            by: Creator::Owner,
        };
        let request = Pending {
            machine: machine.clone(),
            prompt,
        };
        let mut answer = ActAnswer {
            terminal: None,
            machine,
            session,
            kind: ActKind::QueueTake,
            result: Err(ActFailed {
                code: Some(ErrorCode::Conflict),
                message: "changed".to_owned(),
            }),
        };
        shell.keep_draft(key, "typed", cx);
        drop(shell.areas.composer.queue_takes.pending.insert(
            session,
            Pending {
                machine: request.machine.clone(),
                prompt: request.prompt.clone(),
            },
        ));
        shell.queue_take_answered(&answer, cx);
        assert_eq!(shell.areas.composer.drafts.text(key), "typed");
        assert!(!shell.has_queue_take_blocks(session));
        drop(
            shell
                .areas
                .composer
                .queue_takes
                .pending
                .insert(session, request),
        );
        answer.result = Ok(Acted::Done);
        shell.queue_take_answered(&answer, cx);
        assert_eq!(shell.areas.composer.drafts.text(key), "typed\n\nqueued");
        assert_eq!(shell.queue_take_blocks(session), vec![carried]);
    });
}

fn open(shell: &mut Shell, session: SessionId, window: &mut Window, cx: &mut Context<'_, Shell>) {
    shell.open_session(
        Open {
            machine: "fixture".to_owned(),
            session,
            title: "fixture session".to_owned(),
            agent: "fixture harness".to_owned(),
            structured: true,
            live: true,
            archived_at: None,
            binding: None,
        },
        window,
        cx,
    );
}

#[gpui::test]
fn acknowledged_queue_take_survives_a_switch_before_the_composer_repaints(cx: &mut TestAppContext) {
    switch_before_repaint(cx, "typed meanwhile");
}

#[gpui::test]
fn a_large_queue_take_keeps_both_texts_and_retains_the_taken_text_for_persistence(
    cx: &mut TestAppContext,
) {
    switch_before_repaint(cx, &"a".repeat(Drafts::MAX_TEXT));
}

fn switch_before_repaint(cx: &mut TestAppContext, typed: &str) {
    language_tests::init(cx);
    let (shell, cx) = cx.add_window_view(Shell::without_io);
    shell.update_in(cx, |shell, window, cx| {
        let original = SessionId::random();
        let other = SessionId::random();
        shell.keep_draft(DraftKey::Session { session: other }, "other draft", cx);
        open(shell, original, window, cx);
        let carried = ContentBlock::Attachment {
            attachment: AttachmentRef {
                id: AttachmentId::random(),
                name: "fixture.txt".parse().unwrap(),
                kind: AttachmentKind::File,
                mime: "text/plain".parse().unwrap(),
                size: 3,
            },
        };
        let _old = shell.areas.composer.queue_takes.pending.insert(
            original,
            Pending {
                machine: "fixture".to_owned(),
                prompt: QueuedPrompt {
                    id: QueueEntryId::random(),
                    content: vec![
                        ContentBlock::Text {
                            text: "queued".to_owned(),
                        },
                        carried.clone(),
                    ],
                    queued_at: chrono::DateTime::UNIX_EPOCH,
                    revision: 7,
                    by: Creator::Owner,
                },
            },
        );
        shell.areas.session.composer.set_text(typed, window, cx);
        shell.queue_take_answered(
            &ActAnswer {
                terminal: None,
                machine: "fixture".to_owned(),
                session: original,
                kind: ActKind::QueueTake,
                result: Ok(Acted::Done),
            },
            cx,
        );
        open(shell, other, window, cx);
        assert_eq!(shell.areas.session.composer.text(cx), "other draft");
        assert!(shell.queue_take_blocks(other).is_empty());
        open(shell, original, window, cx);
        let expected = format!("{typed}\n\nqueued");
        assert_eq!(shell.areas.session.composer.text(cx), expected);
        assert_eq!(shell.queue_take_blocks(original), vec![carried]);
        let kept = if expected.len() > Drafts::MAX_TEXT {
            "queued"
        } else {
            &expected
        };
        assert_eq!(
            shell
                .areas
                .composer
                .drafts
                .text(DraftKey::Session { session: original }),
            kept
        );
    });
}

#[gpui::test]
fn a_retired_queue_take_connection_has_no_removal_frame(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (link, mut scene) = Scenario::start(&Name::parse("fixture").unwrap()).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    shell.update(cx, |shell, _| {
        let origin = scene.context();
        let link = shell.fixture_link();
        scene.retire(link).unwrap();
        shell.command(Command::Act {
            machine: origin.machine().as_str().to_owned(),
            session: SessionId::random(),
            act: Act::QueueTake {
                connection: origin,
                entry: QueueEntryId::random(),
                revision: 7,
            },
        });
        let answer = (0..32)
            .find_map(|_| {
                let vessel_app_link::Event::Acted(
                    answer @ ActAnswer {
                        kind: ActKind::QueueTake,
                        ..
                    },
                ) = scene.event(link).unwrap()
                else {
                    return None;
                };
                Some(answer)
            })
            .unwrap();
        assert_eq!(
            answer.result.unwrap_err().code,
            Some(ErrorCode::Unavailable)
        );
        assert!(scene.transcript(link).unwrap().is_empty());
        scene.close(link).unwrap();
    });
}
