//! A file being edited, drawn: Paseo's text file toolbar
//! (`file-panels/source/toolbar.tsx`: the size and the lines at the left,
//! the save state and the caret at the right, 36 tall on `surface0` with a
//! hairline under it), its conflict bar under it (`conflict-alert.tsx`),
//! the editor, and Reload's question when the buffer has changes.

use vessel_app_kit::assets::Glyph;
use vessel_app_kit::dialog::{DialogContent, DialogSize, dialog};
use vessel_app_kit::motion::{QUICK, STANDARD};
use vessel_app_kit::theme::spacing;
use vessel_app_kit::ui::{
    AnyElement, Context, Div, IntoElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use vessel_app_kit::{
    ButtonKind, ButtonState, Tokens, Type, TypeExt as _, button, glyph, outline_button,
};
use vessel_app_view::workspace::editor::{ConflictKind, EditorStatus};
use vessel_app_view::workspace::size::size_word;

use super::appear::appear;
use super::editing::Editing;
use crate::shell::Shell;

/// The unsaved mark: a dot six points across.
const DIRTY_DOT: f32 = 6.0;

/// The conflict bar's words never narrow below this, so they wrap under
/// the buttons rather than into a column one word wide.
const CONFLICT_WORDS_LEAST: f32 = 180.0;

/// The editing body under the file's head: toolbar, conflict, editor.
pub(super) fn body(
    shell: &Shell,
    editing: &Editing,
    tokens: &Tokens,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    let words = shell.words.file_browser();
    let Some(editor) = editing.editor.as_ref() else {
        if editing.model.status() == EditorStatus::Failed {
            let why = editing.model.error().unwrap_or_default();
            let opening = editing.opening.clone();
            return super::viewer::failed(
                words.read_failed(),
                why,
                16.0,
                tokens,
                shell.reading_direction(),
            )
            .child(div().child(
                outline_button("code-file-retry", words.retry(), true, tokens).on_click(
                    cx.listener(move |shell, _event, _window, cx| {
                        shell.editor_retry(&opening, cx);
                    }),
                ),
            ))
            .into_any_element();
        }
        return super::frame::localized_note(shell, words.loading(), tokens).into_any_element();
    };
    // The viewer's slot for the body is a plain block of a definite
    // height: the body takes all of it (`flex_1` there did nothing, and
    // the engine's editor, whose height is its parent's, fell back to two
    // rows).
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(toolbar(shell, editing, tokens))
        .children(conflict_bar(shell, editing, tokens, cx))
        .child(div().flex_1().min_h_0().child(editor.element(tokens, cx)))
        .into_any_element()
}

/// The size and lines; the save state; the caret and the selection's
/// button (a view of their own, `editor_status`).
fn toolbar(shell: &Shell, editing: &Editing, tokens: &Tokens) -> Div {
    let neutral = tokens.neutral;
    let words = shell.words();
    let labels = words.labels();
    let whisper = |text: String| {
        div()
            .flex_none()
            .type_(Type::Meta)
            .text_color(neutral.foreground_extra_muted)
            .child(text)
    };
    let size = editing.model.version().map_or(0, |version| version.size);
    let lines = editing.model.content().split('\n').count();
    // Each mark comes in once as its state begins (`appear`).
    let state: Option<AnyElement> = match editing.model.status() {
        EditorStatus::Dirty => Some(appear(
            "code-editor-dirty",
            QUICK,
            div()
                .size(px(DIRTY_DOT))
                .rounded_full()
                .bg(neutral.foreground_extra_muted),
        )),
        EditorStatus::Saving => Some(appear(
            "code-editor-saving-row",
            QUICK,
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(spacing::S2))
                .child(vessel_app_kit::slider::spinner(
                    "code-editor-saving",
                    14.0,
                    neutral.foreground_muted,
                ))
                .child(
                    div()
                        .type_(Type::Meta)
                        .text_color(neutral.foreground_muted)
                        .child(labels.editor_saving),
                ),
        )),
        EditorStatus::Error => Some(appear(
            "code-editor-save-failed",
            QUICK,
            div()
                .type_(Type::Meta)
                .text_color(neutral.destructive)
                .child(labels.editor_save_failed),
        )),
        EditorStatus::Loading
        | EditorStatus::Failed
        | EditorStatus::Clean
        | EditorStatus::Conflict => None,
    };
    div()
        .flex_none()
        .h(px(vessel_app_kit::tabs::HEAD_HEIGHT))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(spacing::S3))
        .px(px(spacing::S3))
        .bg(neutral.surface0)
        .border_b_1()
        .border_color(neutral.border)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(spacing::S2))
                .child(whisper(size_word(size)))
                .child(whisper(words.editor_lines(lines))),
        )
        .children(state)
        .children(editing.status.clone())
}

/// Paseo's conflict bar (`file-panels/source/conflict-alert.tsx`): amber
/// hairline under it, the triangle, the title and what to do, Overwrite (a
/// modified buffer over a changed file) and Reload, both Paseo's outline
/// buttons (`variant="outline"`: no fill, a `borderAccent` hairline). It
/// arrives as a surface (`STANDARD`), once per conflict: its id does not
/// change as Overwrite comes and goes.
fn conflict_bar(
    shell: &Shell,
    editing: &Editing,
    tokens: &Tokens,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    let (kind, overwrite) = editing.model.conflict()?;
    let neutral = tokens.neutral;
    // Paseo's `amber[500]`: the theme's amber status colour.
    let amber = tokens.st_review;
    let labels = shell.words().labels();
    let (title, description) = match (kind, overwrite) {
        (ConflictKind::Deleted, _) => (labels.editor_deleted_title, Some(labels.editor_preserved)),
        (ConflictKind::Changed, true) => (
            labels.editor_changed_on_disk,
            Some(labels.editor_conflict_description),
        ),
        (ConflictKind::Changed, false) => (labels.editor_changed_on_disk, None),
    };
    let actions = (kind == ConflictKind::Changed).then(|| {
        div()
            .flex_none()
            .ml_auto()
            .flex()
            .flex_row()
            .gap(px(spacing::S2))
            .children(overwrite.then(|| {
                outline_button(
                    "code-editor-overwrite",
                    labels.editor_overwrite,
                    true,
                    tokens,
                )
                .on_click(cx.listener(|this, _event, _window, cx| this.editor_overwrite(cx)))
            }))
            .child(
                outline_button("code-editor-reload", labels.editor_reload, true, tokens).on_click(
                    cx.listener(|this, _event, window, cx| this.editor_reload(window, cx)),
                ),
            )
    });
    let copy_draft = editing.can_copy_deleted_draft().then(|| {
        let opening = editing.opening.clone();
        outline_button(
            "code-editor-copy-draft",
            labels.editor_copy_draft,
            true,
            tokens,
        )
        .on_click(cx.listener(move |shell, _event, _window, cx| {
            shell.copy_deleted_draft(&opening, cx);
        }))
    });
    let bar = div()
        .flex_none()
        .min_h(px(spacing::S12))
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(spacing::S3))
        .px(px(spacing::S3))
        .py(px(spacing::S2))
        .bg(neutral.surface1)
        .border_b_1()
        .border_color(amber)
        .child(glyph(Glyph::Alert, 14.0, amber))
        .child(
            div()
                .flex_1()
                .min_w(px(CONFLICT_WORDS_LEAST))
                .flex()
                .flex_col()
                .gap(px(spacing::S1))
                .child(div().type_(Type::Label).text_color(amber).child(title))
                .children(description.map(|text| {
                    div()
                        .type_(Type::Meta)
                        .text_color(neutral.foreground_muted)
                        .child(text)
                })),
        )
        .children(actions)
        .children(copy_draft);
    Some(appear("code-editor-conflict", STANDARD, bar))
}

/// Reload's question while it is asked (Paseo's `confirmDialog`,
/// destructive).
pub(super) fn reload_dialog(
    shell: &Shell,
    tokens: &Tokens,
    window: &mut Window,
    narrow: bool,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    let editing = shell
        .areas
        .workspace
        .code
        .files
        .viewer
        .as_ref()?
        .edit
        .as_ref()?;
    let state = editing.reload.as_ref()?;
    let labels = shell.words().labels();
    let content = DialogContent {
        title: labels.editor_reload_title.into(),
        body: div()
            .type_(Type::Body)
            .text_color(tokens.neutral.foreground_muted)
            .child(labels.editor_reload_message)
            .into_any_element(),
        footer: vec![
            button("code-reload-cancel", labels.cancel, false, tokens)
                .on_click(cx.listener(|this, _event, _window, cx| {
                    this.editor_reload_answered(false, cx);
                }))
                .into_any_element(),
            vessel_app_kit::button_with_kind(
                "code-reload-confirm",
                labels.editor_reload,
                ButtonKind::Destructive,
                ButtonState::Enabled,
                tokens,
            )
            .on_click(
                cx.listener(|this, _event, _window, cx| this.editor_reload_answered(true, cx)),
            )
            .into_any_element(),
        ],
        size: DialogSize::Normal,
    };
    Some(dialog(
        state,
        content,
        tokens,
        window,
        narrow,
        |shell: &mut Shell, _window, cx| shell.editor_reload_answered(false, cx),
        cx,
    ))
}

pub(super) fn back_dialog(
    shell: &Shell,
    viewer: &super::Viewer,
    tokens: &Tokens,
    window: &Window,
    narrow: bool,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    let close = viewer.document.close.as_ref()?;
    let key = close.key;
    let labels = shell.words().labels();
    let content = DialogContent {
        title: labels.editor_discard_title.into(),
        body: div()
            .type_(Type::Body)
            .text_color(tokens.neutral.foreground_muted)
            .child(labels.editor_discard_message)
            .child(div().child(viewer.path.as_str().to_owned()))
            .into_any_element(),
        footer: vec![
            button("code-back-cancel", labels.cancel, false, tokens)
                .on_click(cx.listener(move |this, _event, window, cx| {
                    this.file_back_answered(key, false, window, cx);
                }))
                .into_any_element(),
            vessel_app_kit::button_with_kind(
                "code-back-discard",
                labels.editor_discard,
                ButtonKind::Destructive,
                ButtonState::Enabled,
                tokens,
            )
            .on_click(cx.listener(move |this, _event, window, cx| {
                this.file_back_answered(key, true, window, cx);
            }))
            .into_any_element(),
        ],
        size: DialogSize::Normal,
    };
    Some(dialog(
        &close.dialog,
        content,
        tokens,
        window,
        narrow,
        move |shell: &mut Shell, window, cx| shell.file_back_answered(key, false, window, cx),
        cx,
    ))
}
