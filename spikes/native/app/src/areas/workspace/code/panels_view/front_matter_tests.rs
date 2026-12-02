//! The preview's real front matter cells participate in toolkit selection.

use super::*;
use gpui::{
    AppContext as _, IntoElement, Modifiers, Render, TestAppContext, VisualTestContext,
    WindowOptions,
};
use vessel_app_kit::{Scheme, root};
use vessel_app_view::workspace::front_matter::{MarkdownDocument, markdown_document};

struct Probe {
    path: RelPath,
    document: MarkdownDocument,
}

impl Render for Probe {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        div().w(px(480.0)).children(front_matter(
            &self.document.front_matter,
            &self.path,
            &Tokens::of(Scheme::Dark),
            window,
            cx,
        ))
    }
}

#[gpui::test]
fn markdown_preview_front_matter_cells_copy_literal_text(cx: &mut TestAppContext) {
    crate::shell::language_tests::init(cx);
    let window = cx.update(|cx| {
        cx.open_window(WindowOptions::default(), |window, cx| {
            let probe = cx.new(|_| Probe {
                path: "fixture.md".parse().unwrap(),
                document: markdown_document(
                    "---\n'**Key**': '**Value** <tag> & text'\n---\n# Body\n",
                ),
            });
            root(probe, window, cx)
        })
        .unwrap()
    });
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.activate_window();
        let _paint = window.draw(cx);
    });
    for (selector, expected) in [
        ("code-front-matter-key-0", "**Key**"),
        ("code-front-matter-value-0", "**Value** <tag> & text"),
    ] {
        let cell = cx.debug_bounds(selector).unwrap();
        // Click inside the first glyph after the table's cell padding.
        let x = px(f32::from(cell.left()).mul_add(1.0, spacing::S3_5));
        cx.simulate_click(gpui::point(x, cell.center().y), Modifiers::default());
        cx.simulate_keystrokes(if cfg!(target_os = "macos") {
            "cmd-a cmd-c"
        } else {
            "ctrl-a ctrl-c"
        });
        cx.run_until_parked();
        assert_eq!(
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some(expected),
        );
    }
}
