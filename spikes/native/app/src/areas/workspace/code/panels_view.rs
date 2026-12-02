//! The Files tab's panels drawn (`panels.rs`): Paseo's Preview|Source
//! control in the file's head, and the Markdown preview: the front matter
//! table, then the body through the kit's Markdown, with relative links
//! opening files here. The image panel is `image_view.rs`.

use vessel_app_kit::chat_markdown::{Options, actions::Actions, chat_markdown_with};
use vessel_app_kit::segmented::{SegmentSize, segment, segmented};
use vessel_app_kit::theme::{radius, spacing};
use vessel_app_kit::ui::{
    AnyElement, App, Context, FluentBuilder as _, InteractiveElement as _, IntoElement as _,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, Window, div, px, relative,
};
use vessel_app_kit::{Tokens, Type, TypeExt as _, plain_text, version_of};
use vessel_app_view::workspace::front_matter::FrontMatterRow;
use vessel_app_view::workspace::markdown_paths::{self, Target};
use vessel_app_view::workspace::viewers::Side;
use vessel_proto::workspace::RelPath;

use super::frame::note;
use super::panels::PreviewKey;
use super::{Shown, Viewer};
use crate::shell::Shell;

/// The head's Preview|Source control, for a file with a Preview once its
/// text is read.
pub(super) fn side_control(
    shell: &Shell,
    viewer: &Viewer,
    tokens: &Tokens,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    // Read: shown read-only (`text`), or in the editor (a desktop's width
    // reads into the edit and leaves `text` loading).
    let read = matches!(viewer.text, Shown::Text { .. })
        || viewer
            .edit
            .as_ref()
            .is_some_and(|editing| editing.model.version().is_some());
    if !viewer.look.panel.has_preview() || !read {
        return None;
    }
    let words = shell.t.lang.viewers();
    let chosen = viewer.look.side;
    let one = |id: &'static str, side: Side, label: &'static str, cx: &mut Context<'_, Shell>| {
        segment(id, label, chosen == side, true, SegmentSize::Small, tokens)
            .debug_selector(move || id.to_owned())
            .role(gpui::Role::RadioButton)
            .aria_label(label)
            .on_click(cx.listener(move |shell, _event, _window, cx| shell.code_side(side, cx)))
    };
    Some(
        segmented(SegmentSize::Small)
            .id("code-side")
            .role(gpui::Role::RadioGroup)
            .aria_label(words.file_view)
            .child(one("code-side-preview", Side::Preview, words.preview, cx))
            .child(one("code-side-source", Side::Source, words.source, cx))
            .into_any_element(),
    )
}

/// The Markdown preview of the text shown (the edit's, while one is open),
/// or Paseo's words for a file past its display budget.
pub(super) fn markdown(
    shell: &Shell,
    viewer: &Viewer,
    tokens: &Tokens,
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    let words = shell.t.lang.viewers();
    // Derived once per text (`Look::preview`), not on every render.
    let preview = match (&viewer.edit, &viewer.text) {
        (Some(editing), _) if editing.model.version().is_some() => viewer
            .look
            .preview(PreviewKey::Edit(editing.model.revision()), || {
                editing.model.content().to_owned()
            }),
        // Read only in part (a phone's width reads a page at a time): the
        // Preview draws the whole document or says it cannot.
        (_, Shown::Text { more: true, .. }) => {
            return note(words.too_large, tokens).into_any_element();
        }
        (_, Shown::Text { lines, .. }) => {
            viewer.look.preview(PreviewKey::Read, || lines.join("\n"))
        }
        _ => return note(shell.words().labels().loading, tokens).into_any_element(),
    };
    let Some(document) = preview.document.as_ref() else {
        return note(words.too_large, tokens).into_any_element();
    };
    let from = viewer.path.clone();
    let folder = shell
        .areas
        .workspace
        .code
        .cwd()
        .map(|cwd| cwd.to_string_lossy().into_owned());
    let shell_handle = cx.entity().downgrade();
    let actions = Actions::new(move |href, _window, cx| {
        match markdown_paths::target(href.as_str(), &from, folder.as_deref()) {
            Target::Web(url) => cx.open_url(&url),
            Target::File(path) => {
                let _gone = shell_handle.update(cx, |shell, cx| shell.open_file(path, cx));
            }
            Target::Data(_) | Target::None => {}
        }
    })
    .with_images(viewer.look.pictures.resolver());
    let body = chat_markdown_with(
        "code-markdown-preview",
        &document.body,
        preview.version,
        Options {
            actions: Some(actions),
            ..Options::default()
        },
        tokens,
        window,
        cx,
    );
    cx.defer_in(window, Shell::preview_pictures);
    let metadata = front_matter(&document.front_matter, &viewer.path, tokens, window, cx);
    let width = shell.prefs.settings.appearance.content_width.points();
    div()
        .id("code-markdown-scroll")
        .debug_selector(|| "code-markdown-scroll".to_owned())
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&viewer.look.preview_scroll)
        .child(
            div()
                .debug_selector(|| "code-markdown-column".to_owned())
                .w_full()
                .when_some(width, |column, width| column.max_w(px(f32::from(width))))
                .mx_auto()
                .px(px(spacing::S6))
                .py(px(spacing::S4))
                // The document's ink: the kit's Markdown draws in the
                // colour it is given (the conversation's bubbles set theirs).
                .text_color(tokens.neutral.foreground)
                .children(metadata)
                .child(body),
        )
        .into_any_element()
}

/// Paseo's front matter table (`markdown-preview/index.tsx`): a bordered
/// box, radius 8, 24 above the body; each row a key cell (30% of the
/// width, at most 180, on the second surface, the key mono in the muted
/// ink) and a value cell, both 12 across and 8 down, 14/20 text alike; a
/// hairline between rows.
fn front_matter(
    rows: &[FrontMatterRow],
    path: &RelPath,
    tokens: &Tokens,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    if rows.is_empty() {
        return None;
    }
    let neutral = tokens.neutral;
    // Cell content also participates in keyed state, so an updated YAML
    // value replaces the old selection text even when the body is unchanged.
    let source = version_of(path);
    let table = div()
        .flex()
        .flex_col()
        .mb(px(spacing::S6))
        .border_1()
        .border_color(neutral.border)
        .rounded(px(radius::R2))
        .overflow_hidden()
        .children(rows.iter().enumerate().map(|(index, row)| {
            div()
                .flex()
                .flex_row()
                .items_stretch()
                .when(index > 0, |line| {
                    line.border_t_1().border_color(neutral.border)
                })
                .child(
                    div()
                        .debug_selector(move || format!("code-front-matter-key-{index}"))
                        // A fixed share, as Paseo's basis: every key
                        // column the same width, a long key wrapping.
                        .w(relative(KEY_SHARE))
                        .max_w(px(KEY_MAX))
                        .flex_shrink_0()
                        .min_w(px(spacing::S0))
                        .px(px(spacing::S3))
                        .py(px(spacing::S2))
                        .bg(neutral.surface2)
                        .type_(Type::MonoBody)
                        .text_color(neutral.foreground_muted)
                        .child(plain_text(
                            ("code-front-matter-key", index),
                            &row.key,
                            source,
                            window,
                            cx,
                        )),
                )
                .child(
                    div()
                        .debug_selector(move || format!("code-front-matter-value-{index}"))
                        .flex_1()
                        .min_w(px(spacing::S0))
                        .px(px(spacing::S3))
                        .py(px(spacing::S2))
                        .type_(Type::Label)
                        .font_weight(gpui::FontWeight::NORMAL)
                        .text_color(neutral.foreground)
                        .child(plain_text(
                            ("code-front-matter-value", index),
                            &row.value,
                            source,
                            window,
                            cx,
                        )),
                )
        }));
    Some(table.into_any_element())
}

/// The key cell's share of the row (Paseo's `flexBasis: "30%"`).
const KEY_SHARE: f32 = 0.3;
/// The key cell's widest (Paseo's `maxWidth: 180`).
const KEY_MAX: f32 = 180.0;

#[cfg(test)]
#[cfg(not(target_arch = "wasm32"))]
mod front_matter_tests;
