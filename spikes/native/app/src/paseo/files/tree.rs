//! Virtualized native explorer rows for lazy daemon folder listings.

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, MouseButton, MouseDownEvent,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use vessel_app_kit::assets::Glyph;
use vessel_app_kit::theme::spacing;
use vessel_app_kit::{Tokens, Type, TypeExt as _, glyph, outline_button};
use vessel_app_view::workspace::file_tree::{Listing, TreeRow};
use vessel_proto::workspace::{EntryKind, RelPath};

use super::{FilesPage, actions, os_actions};

pub(super) fn render(
    page: &FilesPage,
    tokens: &Tokens,
    window: &Window,
    cx: &mut Context<'_, FilesPage>,
) -> AnyElement {
    let epoch = page.listing_epoch;
    let refresh = outline_button("paseo-files-refresh", "Refresh", true, tokens).on_click(
        cx.listener(move |page, _event, _window, cx| {
            if page.listing_epoch == epoch && page.scope(cx).is_some() {
                page.refresh_tree(cx);
            }
        }),
    );
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .justify_between()
                .items_center()
                .p(px(spacing::S2))
                .child(actions::toolbar(page, tokens, cx))
                .child(refresh),
        )
        .children(os_actions::controls(page, None, tokens, cx))
        .child(
            div()
                .id("paseo-files-tree-focus")
                .track_focus(&page.actions.focus)
                .tab_index(0)
                .on_key_down(cx.listener(FilesPage::tree_key))
                .flex_1()
                .min_h_0()
                .child(page.list.element(cx.processor(
                    |page: &mut FilesPage, index, _window, cx| {
                        row(page, index, &vessel_app_kit::tokens(cx), cx)
                    },
                ))),
        )
        .children(actions::overlays(page, tokens, window, cx))
        .into_any_element()
}

fn indent(depth: usize) -> gpui::Pixels {
    px(f32::from(u16::try_from(depth.min(32)).unwrap_or(32)).mul_add(spacing::S3, spacing::S3))
}

fn row(
    page: &FilesPage,
    index: usize,
    tokens: &Tokens,
    cx: &mut Context<'_, FilesPage>,
) -> AnyElement {
    let Some(row) = page.rows.get(index) else {
        return div().into_any_element();
    };
    let frame = div()
        .w_full()
        .pl(indent(row.depth()))
        .pr(px(spacing::S2))
        .py(px(spacing::S1_5));
    let quiet = |text: gpui::SharedString| {
        div()
            .type_(Type::Meta)
            .text_color(tokens.neutral.foreground_muted)
            .child(text)
    };
    let epoch = page.listing_epoch;
    match row {
        TreeRow::Loading { .. } => frame
            .child(quiet("Loading folder…".into()))
            .into_any_element(),
        TreeRow::More { .. } => frame
            .child(quiet("More entries in this folder".into()))
            .into_any_element(),
        TreeRow::Empty { .. } => frame.child(quiet("Empty folder".into())).into_any_element(),
        TreeRow::Failed { dir, message, .. } => frame
            .flex()
            .items_center()
            .gap(px(spacing::S2))
            .child(quiet(message.clone().into()))
            .child(folder_retry(dir, index, epoch, tokens, cx))
            .into_any_element(),
        TreeRow::Entry {
            dir,
            index: entry_index,
            path,
            open,
            ..
        } => {
            let Some(Listing::Listed(listing)) = page.listings.get(dir) else {
                return div().into_any_element();
            };
            let Some(entry) = listing.entries.get(*entry_index) else {
                return div().into_any_element();
            };
            let folder = entry.kind == EntryKind::Dir;
            let icon = match (folder, open) {
                (false, _) => Glyph::File,
                (true, true) => Glyph::ChevronDown,
                (true, false) => Glyph::ChevronRight,
            };
            let path = path.clone();
            let menu_path = path.clone();
            let selected = page.actions.selected.as_ref() == Some(&path);
            let hover = match tokens.scheme {
                vessel_app_kit::Scheme::Dark => tokens.neutral.surface3,
                vessel_app_kit::Scheme::Light => tokens.neutral.surface1,
            };
            frame
                .id(("paseo-files-tree", index))
                .flex()
                .items_center()
                .gap(px(spacing::S2))
                .cursor_pointer()
                .when(selected, |row| row.bg(tokens.neutral.surface2))
                .hover(move |style| style.bg(hover))
                .child(glyph(icon, 16.0, tokens.neutral.foreground_muted))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .type_(Type::Body)
                        .text_color(tokens.neutral.foreground)
                        .child(entry.name.clone()),
                )
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |page, event: &MouseDownEvent, window, cx| {
                        if page.listing_epoch == epoch {
                            page.open_tree_menu(&menu_path, event.position, window, cx);
                        }
                    }),
                )
                .on_click(cx.listener(move |page, _event, window, cx| {
                    if page.listing_epoch != epoch || !page.select_tree_entry(&path, window, cx) {
                        return;
                    }
                    if folder {
                        page.toggle_folder(&path, cx);
                    } else {
                        page.open_path(path.clone(), window, cx);
                    }
                }))
                .into_any_element()
        }
    }
}

fn folder_retry(
    dir: &RelPath,
    index: usize,
    epoch: u64,
    tokens: &Tokens,
    cx: &mut Context<'_, FilesPage>,
) -> impl IntoElement {
    let path = dir.clone();
    outline_button(("paseo-files-folder-retry", index), "Retry", true, tokens).on_click(
        cx.listener(move |page, _event, _window, cx| {
            if page.listing_epoch == epoch {
                page.list_folder(path.clone(), cx);
            }
        }),
    )
}
