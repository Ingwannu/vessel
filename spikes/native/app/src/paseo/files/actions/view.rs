//! Native entry menu, naming form and explicitly confirmed deletion.

use std::rc::Rc;

use gpui::{
    AnyElement, Context, Div, IntoElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use vessel_app_kit::dialog::{DialogContent, DialogSize, dialog};
use vessel_app_kit::theme::spacing;
use vessel_app_kit::{
    ButtonKind, ButtonState, MenuHandlers, MenuItem, Tokens, Type, TypeExt as _, breakpoint,
    button_with_kind, menu, outline_button,
};
use vessel_app_link::paseo::files::NewEntryKind;
use vessel_proto::workspace::RelPath;

use super::{FilesPage, Intent, Prompt};

pub(in crate::paseo::files) fn toolbar(
    page: &FilesPage,
    tokens: &Tokens,
    cx: &mut Context<'_, FilesPage>,
) -> Div {
    let mut bar = div().flex().gap(px(spacing::S1_5)).items_center();
    if page.entry_ops(cx) {
        let epoch = page.listing_epoch;
        for (id, label, kind) in [
            ("paseo-files-new-file", "New File", NewEntryKind::File),
            (
                "paseo-files-new-folder",
                "New Folder",
                NewEntryKind::Directory,
            ),
        ] {
            bar = bar.child(
                outline_button(id, label, !page.actions.pending, tokens).on_click(cx.listener(
                    move |page, _event, window, cx| {
                        if page.listing_epoch == epoch {
                            page.begin_entry_prompt(
                                Intent::Create {
                                    parent: RelPath::root(),
                                    kind,
                                },
                                window,
                                cx,
                            );
                        }
                    },
                )),
            );
        }
    }
    bar
}

pub(in crate::paseo::files) fn overlays(
    page: &FilesPage,
    tokens: &Tokens,
    window: &Window,
    cx: &mut Context<'_, FilesPage>,
) -> Vec<AnyElement> {
    let mut children = Vec::new();
    if let Some(error) = page.actions.notice {
        children.push(super::super::note(error.to_string(), tokens).into_any_element());
    }
    children.extend(entry_menu(page, tokens, window, cx));
    if let Some(prompt) = &page.actions.prompt {
        children.push(entry_dialog(page, prompt, tokens, window, cx));
    }
    children
}

fn entry_menu(
    page: &FilesPage,
    tokens: &Tokens,
    window: &Window,
    cx: &mut Context<'_, FilesPage>,
) -> Option<AnyElement> {
    if !page.actions.menu.is_open() || !page.entry_ops(cx) {
        return None;
    }
    let path = page.actions.selected.as_ref()?;
    let (_, folder) = page.tree_entry(path)?;
    let mut choices = Vec::new();
    let mut items = Vec::new();
    if folder {
        choices.extend([
            Intent::Create {
                parent: path.clone(),
                kind: NewEntryKind::File,
            },
            Intent::Create {
                parent: path.clone(),
                kind: NewEntryKind::Directory,
            },
        ]);
        items.extend([MenuItem::new("New File"), MenuItem::new("New Folder")]);
    }
    choices.push(Intent::Rename(path.clone()));
    choices.push(Intent::Delete {
        path: path.clone(),
        folder,
    });
    items.push(MenuItem::new("Rename"));
    items.push(MenuItem::danger("Delete"));
    let epoch = page.listing_epoch;
    let handlers = MenuHandlers {
        state: |page: &mut FilesPage| &mut page.actions.menu,
        chose: Rc::new(move |page, index, window, cx| {
            if page.listing_epoch == epoch
                && let Some(intent) = choices.get(index)
            {
                page.begin_entry_prompt(intent.clone(), window, cx);
            }
        }),
    };
    menu(
        "paseo-files-entry-menu",
        &page.actions.menu,
        &items,
        &handlers,
        tokens,
        breakpoint::phone(window),
        cx,
    )
}

fn entry_dialog(
    page: &FilesPage,
    prompt: &Prompt,
    tokens: &Tokens,
    window: &Window,
    cx: &mut Context<'_, FilesPage>,
) -> AnyElement {
    let (title, submit, destructive, description) = match &prompt.intent {
        Intent::Create {
            parent,
            kind: NewEntryKind::File,
        } => ("New File", "Create", false, location(parent)),
        Intent::Create {
            parent,
            kind: NewEntryKind::Directory,
        } => ("New Folder", "Create", false, location(parent)),
        Intent::Rename(path) => ("Rename", "Rename", false, path.as_str().to_owned()),
        Intent::Delete { path, folder: true } => (
            "Delete folder?",
            "Delete",
            true,
            format!("Permanently delete {} and all its contents?", path.as_str()),
        ),
        Intent::Delete {
            path,
            folder: false,
        } => (
            "Delete file?",
            "Delete",
            true,
            format!("Permanently delete {}?", path.as_str()),
        ),
    };
    let id = prompt.id;
    let busy = page.actions.pending;
    let cancel = outline_button("paseo-files-entry-cancel", "Cancel", !busy, tokens).on_click(
        cx.listener(move |page, _event, window, cx| page.dismiss_entry_dialog(id, window, cx)),
    );
    let submit = button_with_kind(
        "paseo-files-entry-confirm",
        if busy { "Working…" } else { submit },
        if destructive {
            ButtonKind::Destructive
        } else {
            ButtonKind::Primary
        },
        if busy {
            ButtonState::Disabled
        } else {
            ButtonState::Enabled
        },
        tokens,
    )
    .on_click(cx.listener(move |page, _event, window, cx| {
        let name = page
            .actions
            .prompt
            .as_ref()
            .and_then(|prompt| prompt.field.as_ref())
            .map_or_else(String::new, |field| field.text(cx));
        page.submit_entry(id, name, window, cx);
    }));
    let body = div()
        .flex()
        .flex_col()
        .gap(px(spacing::S2))
        .type_(Type::Body)
        .child(description)
        .children(prompt.field.as_ref().map(|field| {
            div()
                .p(px(spacing::S1_5))
                .border_1()
                .border_color(tokens.neutral.border_accent)
                .rounded(px(spacing::S1))
                .child(field.input(tokens, cx))
        }))
        .children(prompt.error.map(|error| div().child(error.to_string())));
    dialog(
        &prompt.dialog,
        DialogContent {
            title: title.into(),
            body: body.into_any_element(),
            footer: vec![cancel.into_any_element(), submit.into_any_element()],
            size: DialogSize::Normal,
        },
        tokens,
        window,
        breakpoint::phone(window),
        move |page, window, cx| page.dismiss_entry_dialog(id, window, cx),
        cx,
    )
}

fn location(parent: &RelPath) -> String {
    if parent.is_root() {
        "Workspace root".to_owned()
    } else {
        parent.as_str().to_owned()
    }
}
