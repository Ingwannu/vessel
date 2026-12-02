//! A mounted Files Markdown document through the real width and side controls.

use gpui::{
    AppContext as _, Entity, IntoElement, Modifiers, Render, ScrollDelta, ScrollEvent,
    TestAppContext, VisualTestContext, point, px, size,
};
use vessel_app_kit::Reveal;
use vessel_app_kit::ui::{Context, Window, div};
use vessel_app_link::{Event, testing::Scenario, workspace::Answer};
use vessel_app_view::machine_book::Name;
use vessel_app_view::prefs::{ContentWidth, PreferenceChange};
use vessel_proto::workspace::{
    DirEntry, DirListing, EntryKind, ListDir, ReadFile, RelPath, WorkspaceRoot,
};
use vessel_proto::{Call, Outcome, Reply};

use super::{Shell, Tab, finish_text, shown, source_tests};

// Mount the real panel frame and width allocator. A blank sibling avoids
// starting the rest of the session UI's independent calls in this fixture.
struct PreviewPane(Entity<Shell>);

impl Render for PreviewPane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        self.0.update(cx, |shell, cx| {
            super::super::frame::code_beside(shell, div(), &vessel_app_kit::tokens(cx), window, cx)
        })
    }
}

fn paint(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.run_until_parked();
}

fn enter_files(
    shell: &mut Shell,
    scene: &mut Scenario,
    cx: &mut Context<'_, Shell>,
) -> WorkspaceRoot {
    let (session, project) = source_tests::prepare(shell, &scene.context());
    source_tests::root(scene, shell, session, project);
    source_tests::ready(scene, shell);
    let root = WorkspaceRoot::Project { project };
    let expected = ListDir {
        root,
        dir: RelPath::root(),
        ignored: true,
    };
    shell.code_tab(Tab::Files, cx);
    let request = scene.request(shell.fixture_link()).unwrap();
    assert!(
        matches!(&request, Call::ListDir(ask) if *ask == expected),
        "{request:?}"
    );
    scene
        .reply(
            shell.fixture_link(),
            Outcome::Ok(Reply::ListDir(DirListing {
                entries: vec![DirEntry {
                    name: "guide.md".to_owned(),
                    kind: EntryKind::File,
                    size: None,
                    ignored: false,
                }],
                more: false,
            })),
        )
        .unwrap();
    for _ in 0..32 {
        if let Event::Workspace {
            machine,
            answer: answer @ Answer::Listed { .. },
        } = scene.event(shell.fixture_link()).unwrap()
        {
            assert!(matches!(&answer, Answer::Listed { ask, .. } if *ask == expected));
            assert_eq!(machine, scene.context().machine().as_str());
            assert!(shell.workspace_answer(&machine, answer, cx));
            return root;
        }
    }
    panic!("expected the mounted Files tab's root reply");
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx.debug_bounds(selector).unwrap();
    cx.simulate_click(bounds.center(), Modifiers::none());
    paint(cx);
}

#[gpui::test]
fn markdown_preview_follows_content_width_and_keeps_its_scroll_apart_from_source(
    cx: &mut TestAppContext,
) {
    crate::shell::language_tests::init(cx);
    let (link, mut scene) = Scenario::start(&Name::parse("fixture").unwrap()).unwrap();
    let (pane, cx) = cx.add_window_view(move |window, cx| {
        PreviewPane(cx.new(|cx| Shell::with_test_link(window, cx, link)))
    });
    let shell = pane.read_with(cx, |pane, _| pane.0.clone());
    cx.simulate_resize(size(px(500.0), px(730.0)));
    let root = shell.update_in(cx, |shell, window, cx| {
        window.activate_window();
        shell.prefs.settings.layout.panel_width = Some(1400);
        enter_files(shell, &mut scene, cx)
    });
    paint(cx);
    shell.update(cx, |shell, cx| {
        // Open in the real compact read-only layout, then widen this same opening.
        assert!(shell.areas.workspace.code.files.narrow.get());
        let path: RelPath = "guide.md".parse().unwrap();
        shell.open_file(path.clone(), cx);
        let expected = ReadFile {
            root,
            path,
            offset: 0,
            limit: None,
        };
        let request = scene.request(shell.fixture_link()).unwrap();
        assert!(
            matches!(&request, Call::ReadFile(ask) if *ask == expected),
            "{request:?}"
        );
        let scope = shown(shell).document.scope.as_ref().unwrap();
        assert_eq!(scope.connection(), &scene.context());
        assert_eq!(scope.root(), root);
        finish_text(
            shell,
            &mut scene,
            "# Guide\n\n".to_owned() + &"A retained paragraph.\n\n".repeat(160),
            cx,
        );
        assert!(shown(shell).edit.is_none());
        cx.notify();
    });
    cx.simulate_resize(size(px(2400.0), px(830.0)));
    let width = |cx: &mut VisualTestContext, preset| {
        shell.update_in(cx, |shell, window, cx| {
            shell.prefer(&PreferenceChange::ContentWidth(preset), window, cx);
        });
        paint(cx);
        cx.debug_bounds("code-markdown-column").unwrap().size.width
    };
    let default = width(cx, ContentWidth::Comfortable);
    let wide = width(cx, ContentWidth::Wide);
    let full = width(cx, ContentWidth::Full);
    assert!(default < wide && wide < full);

    let bounds = cx.debug_bounds("code-markdown-scroll").unwrap();
    cx.simulate_event(ScrollEvent {
        position: bounds.center(),
        delta: ScrollDelta::Pixels(point(px(0.0), px(-520.0))),
        ..ScrollEvent::default()
    });
    let preview = shell.read_with(cx, |shell, _| shown(shell).look.preview_scroll.offset());
    assert!(preview.y < px(0.0));
    click(cx, "code-side-source");
    shell.update(cx, |shell, cx| {
        shown(shell).list.reveal(62, Reveal::Top);
        cx.notify();
    });
    paint(cx);
    let source = shell.read_with(cx, |shell, _| shown(shell).list.top());
    assert!(source.0 > 0);
    click(cx, "code-side-preview");
    assert_eq!(
        shell.read_with(cx, |shell, _| shown(shell).look.preview_scroll.offset()),
        preview
    );
    click(cx, "code-side-source");
    assert_eq!(
        shell.read_with(cx, |shell, _| shown(shell).list.top()),
        source
    );
    shell.update_in(cx, |shell, window, cx| {
        shell.prefer(
            &PreferenceChange::ContentWidth(ContentWidth::Comfortable),
            window,
            cx,
        );
        scene.close(shell.fixture_link()).unwrap();
    });
}
