//! Exercise the rendered pill and dialog against an isolated shell.
use super::*;
use crate::shell::language_tests::{init, named_button};
use gpui::{Modifiers, TestAppContext, VisualTestContext, px, size};
use vessel_app_view::{
    composer::context::{ContextId, ContextText, ContextTitle, Payload, Selection, WorkspaceFile},
    localization::Locale,
    machine_book::Name,
};
use vessel_proto::{
    ProjectId,
    workspace::{RelPath, WorkspaceRoot},
};

fn snapshot(kind: ContextKind, title: &str) -> ContextAttachment {
    ContextAttachment::Snapshot {
        kind,
        payload: Payload {
            id: ContextId::parse(title).unwrap(),
            title: ContextTitle::parse(title).unwrap(),
            text: ContextText::parse("Retained fixture content").unwrap(),
            url: None,
        },
    }
}

fn show(shell: &gpui::Entity<Shell>, cx: &mut VisualTestContext, item: ContextAttachment) {
    shell.update(cx, |shell, cx| {
        let contexts = &mut shell.areas.composer.contexts;
        drop(contexts.remove(DraftKey::New));
        contexts.tray(DraftKey::New).add(item).unwrap();
        cx.notify();
    });
    cx.run_until_parked();
}

fn click_pill(cx: &mut VisualTestContext) {
    let pill = cx.debug_bounds("composer-context-0").unwrap();
    cx.simulate_click(pill.center(), Modifiers::none());
    cx.run_until_parked();
}

#[gpui::test]
fn context_pill_names_and_previews_follow_the_rendered_attachment(cx: &mut TestAppContext) {
    use ContextKind::{BrowserElement, ChatHistory, PullCheck, PullComment, PullReview};

    init(cx);
    let (shell, cx) = cx.add_window_view(Shell::without_io);
    cx.simulate_resize(size(px(1280.0), px(900.0)));
    let handle = cx.update(|window, _| window.window_handle());
    assert!(cx.simulate_accessibility_activation(handle));
    shell.update_in(cx, |shell, window, cx| {
        window.activate_window();
        shell.areas.draft.composer.focus(window, cx);
    });

    let cases = [
        (
            BrowserElement,
            "Selected heading",
            "Open browser element attachment",
            "브라우저 요소 첨부 열기",
        ),
        (
            PullComment,
            "Pull comment",
            "Open context attachment",
            "컨텍스트 첨부 열기",
        ),
        (
            PullReview,
            "Pull review",
            "Open context attachment",
            "컨텍스트 첨부 열기",
        ),
        (
            PullCheck,
            "Pull check",
            "Open context attachment",
            "컨텍스트 첨부 열기",
        ),
        (
            ChatHistory,
            "Previous conversation",
            "Open chat history attachment",
            "대화 기록 첨부 열기",
        ),
    ];
    for (kind, title, english, korean) in cases {
        let item = snapshot(kind, title);
        show(&shell, cx, item.clone());
        assert!(named_button(cx, english), "{title}");
        shell.update_in(cx, |shell, window, cx| {
            let words = Translator::get(Locale::from_tag("ko").unwrap()).unwrap();
            shell.apply_language(words, window, cx);
        });
        assert!(named_button(cx, korean), "{title}");
        assert!(!named_button(cx, english), "{title}");
        click_pill(cx);
        shell.read_with(cx, |shell, _| {
            assert_eq!(
                shell.areas.composer.context_preview.item.as_ref(),
                Some(&item)
            );
        });
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        shell.update_in(cx, |shell, window, cx| {
            assert!(shell.areas.composer.context_preview.item.is_none());
            assert!(
                shell
                    .areas
                    .draft
                    .composer
                    .focus_handle(cx)
                    .is_focused(window)
            );
            let words = Translator::get(vessel_app_view::localization::ENGLISH).unwrap();
            shell.apply_language(words, window, cx);
        });
    }
}

#[gpui::test]
fn a_workspace_file_pill_keeps_its_body_non_opening(cx: &mut TestAppContext) {
    init(cx);
    let (shell, cx) = cx.add_window_view(Shell::without_io);
    cx.simulate_resize(size(px(1280.0), px(900.0)));
    show(
        &shell,
        cx,
        ContextAttachment::WorkspaceFile(WorkspaceFile {
            scope: ContextScope {
                machine: Name::parse("fixture").unwrap(),
                root: WorkspaceRoot::Project {
                    project: ProjectId::random(),
                },
            },
            path: "fixture.txt".parse::<RelPath>().unwrap(),
            selection: Selection::Whole,
        }),
    );
    click_pill(cx);
    shell.read_with(cx, |shell, _| {
        assert!(shell.areas.composer.context_preview.item.is_none());
        assert!(shell.composer_has_context(DraftKey::New));
    });
}
