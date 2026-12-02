//! The numeric width field follows the same commit-on-Enter/blur pattern
//! as Terminal scrollback. Presets and manual input change the one width
//! consumed by the conversation and composer.

#[cfg(test)]
mod tests;

use std::cell::Cell;

use gpui::Subscription;
use vessel_app_kit::theme::spacing::{S2, S24};
use vessel_app_kit::ui::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use vessel_app_kit::{TextField, Tokens, outline_button};
use vessel_app_view::prefs::{ContentPixels, ContentWidth, PreferenceChange};

use super::{List, general::select_for};
use crate::shell::Shell;

pub(super) struct State {
    field: TextField,
    placeholder: Cell<Option<&'static str>>,
    _blurred: Subscription,
}

impl State {
    pub(super) fn new(window: &mut Window, cx: &mut Context<'_, Shell>) -> Self {
        let field = TextField::new(
            "",
            |shell: &mut Shell, text, window, cx| shell.commit_width(&text, window, cx),
            window,
            cx,
        );
        let focus = field.focus_handle(cx);
        let blurred = cx.on_blur(&focus, window, |shell, window, cx| {
            let text = shell.areas.settings.width.field.text(cx);
            shell.commit_width(&text, window, cx);
        });
        Self {
            field,
            placeholder: Cell::new(None),
            _blurred: blurred,
        }
    }
}

impl Shell {
    fn commit_width(&mut self, text: &str, window: &mut Window, cx: &mut Context<'_, Self>) {
        let before = self.prefs.settings.appearance.content_width;
        let width = ContentPixels::from_draft(text).map_or(before, |pixels| before.commit(pixels));
        self.set_width_field(width, window, cx);
    }

    fn set_width_field(
        &mut self,
        width: ContentWidth,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if width != self.prefs.settings.appearance.content_width {
            self.prefer(&PreferenceChange::ContentWidth(width), window, cx);
        }
        sync_field(&self.areas.settings.width.field, width, window, cx);
    }
}

fn sync_field(
    field: &TextField,
    width: ContentWidth,
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) {
    let text = width
        .points()
        .map_or_else(String::new, |pixels| pixels.to_string());
    if field.text(cx) != text {
        field.set_text(&text, window, cx);
    }
}

pub(super) fn controls(
    shell: &Shell,
    tokens: &Tokens,
    compact: bool,
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    let state = &shell.areas.settings.width;
    let field = &state.field;
    let width = shell.prefs.settings.appearance.content_width;
    if !field.focus_handle(cx).is_focused(window) {
        sync_field(field, width, window, cx);
    }
    let words = shell.words.general();
    field.set_accessible_label(words.content_width_field(), cx);
    // Changing the editor's placeholder invalidates it, so update only
    // when localizing the field rather than every time it is painted.
    let placeholder = words.content_width_full();
    if state.placeholder.replace(Some(placeholder)) != Some(placeholder) {
        field.set_placeholder(placeholder, window, cx);
    }
    let preset = select_for(
        List::Width,
        shell.words.appearance().content_width(),
        shell,
        compact,
        tokens,
        cx,
    );
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(S2))
        .child(preset)
        .child(div().w(px(S24)).child(field.element(tokens, compact, cx)))
        .children((width != ContentWidth::Comfortable).then(|| {
            outline_button(
                "content-width-reset",
                words.content_width_reset(),
                true,
                tokens,
            )
            .debug_selector(|| "content-width-reset".to_owned())
            .on_click(cx.listener(|shell, _event, window, cx| {
                shell.set_width_field(ContentWidth::Comfortable, window, cx);
            }))
        }))
        .into_any_element()
}
