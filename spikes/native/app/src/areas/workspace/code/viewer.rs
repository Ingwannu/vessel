//! A file shown in the Files tab: Back and its path (and "Add lines to
//! chat" while lines are chosen), then its lines numbered and coloured by
//! the page's lexer; a click on a number chooses the line, Shift-click
//! extends the choice.

use vessel_app_kit::assets::Glyph;
use vessel_app_kit::reading_direction::ReadingDirection;
use vessel_app_kit::ui::{
    AnyElement, ClickEvent, Context, Div, FluentBuilder as _, HighlightStyle,
    InteractiveElement as _, IntoElement as _, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, StyledText, Window, div, px,
};
use vessel_app_kit::{CodeTokens, Tokens, Type, TypeExt as _, glyph};
use vessel_app_view::connection::ConnectionContext;
use vessel_app_view::workspace::file_ticket::FileTicket;
use vessel_app_view::workspace::syntax::{TokenKind, language_of, tokenize};

use super::frame::localized_note;
use super::{Shown, Tab, Viewer};
use crate::areas::workspace::open_targets::{ForgeFile, ForgeSelection};
use crate::shell::Shell;

impl Shell {
    /// A blob is offered only for the exact admitted Files opening. A stale
    /// file has no target, even when the enclosing checkout supports a tree.
    pub(in crate::areas::workspace) fn code_forge_file(
        &self,
        scope: &vessel_app_view::workspace::file_scope::FileScope,
    ) -> Option<ForgeSelection> {
        let panel = &self.areas.workspace.code;
        let Some(viewer) = panel
            .files
            .viewer
            .as_ref()
            .filter(|_| panel.open && panel.tab == Tab::Files)
        else {
            return Some(ForgeSelection::Tree);
        };
        let (_, line, opening) = self.code_shown_file(scope.connection())?;
        let (admitted, _) = panel.scoped_root_origin()?;
        (admitted == *scope && viewer.document.scope.as_ref() == Some(scope)).then(|| {
            ForgeSelection::File(ForgeFile {
                path: viewer.path.clone(),
                line,
                opening,
            })
        })
    }

    /// The file the Files tab shows for the open session, for the header's
    /// Open (Paseo's active file): its path on the machine and the line it
    /// was opened at.
    pub(in crate::areas::workspace) fn code_shown_file(
        &self,
        connection: &ConnectionContext,
    ) -> Option<(std::path::PathBuf, Option<u32>, FileTicket)> {
        let panel = &self.areas.workspace.code;
        let (machine, session) = self.code_session()?;
        let target = panel.target.as_ref()?;
        if !panel.open
            || panel.tab != Tab::Files
            || target.machine != machine
            || target.session != session
        {
            return None;
        }
        let viewer = panel.files.viewer.as_ref()?;
        if viewer.opened_on.as_ref() != Some(connection) {
            return None;
        }
        if let Some(scope) = &viewer.document.scope {
            let (_, root) = panel.root()?;
            if scope.connection() != connection || panel.file_scope(*root).as_ref() != Some(scope) {
                return None;
            }
        }
        Some((
            target.cwd.as_ref()?.join(viewer.path.as_str()),
            viewer.requested_line,
            viewer.document.instance,
        ))
    }
}

/// The file shown: Back and its path, then its lines, or the editor when
/// it is edited in place.
pub(super) fn viewer_element(
    shell: &Shell,
    viewer: &Viewer,
    tokens: &Tokens,
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    if let Some(editing) = &viewer.edit
        && (viewer.goto.is_some()
            || editing.stale
            || (editing.editor.is_none() && editing.model.version().is_some()))
    {
        // The control is made, or a reload's text put in it, on the next
        // frame: an answer brings no window.
        cx.defer_in(window, Shell::editor_frame);
    }
    // Paseo's panels: the image drawn on a machine that reads its bytes,
    // a Markdown file's Preview, else its Source.
    let body: AnyElement = if let Some(image) = &viewer.look.image {
        super::image_view::image(shell, image, tokens, window, cx)
    } else if viewer.look.previewing() {
        super::panels_view::markdown(shell, viewer, tokens, window, cx)
    } else if let Some(editing) = &viewer.edit {
        super::editing_view::body(shell, editing, tokens, cx)
    } else {
        read_only_body(shell, viewer, tokens, cx)
    };
    let narrow = vessel_app_kit::breakpoint::phone(window);
    div()
        .flex_1()
        .min_h(px(0.0))
        .flex()
        .flex_col()
        .child(file_header(shell, viewer, tokens, cx))
        .child(div().flex_1().min_h(px(0.0)).child(body))
        .children(super::editing_view::reload_dialog(
            shell, tokens, window, narrow, cx,
        ))
        .children(super::editing_view::back_dialog(
            shell, viewer, tokens, window, narrow, cx,
        ))
        .into_any_element()
}

/// The file's translated toolbar follows the reading edge; paths and
/// source text keep their coordinates and caret semantics.
fn file_header(
    shell: &Shell,
    viewer: &Viewer,
    tokens: &Tokens,
    cx: &mut Context<'_, Shell>,
) -> Div {
    let neutral = tokens.neutral;
    let hover = neutral.surface2;
    let instance = viewer.document.instance;
    let direction = shell.reading_direction();
    div()
        .flex()
        .map(|head| direction.row(head))
        .items_center()
        .gap(px(8.0))
        .min_h(px(36.0))
        .px(px(8.0))
        .border_b_1()
        .border_color(neutral.border)
        .child(
            div()
                .id("code-back")
                .debug_selector(|| "code-file-back".to_owned())
                .role(gpui::Role::Button)
                .focusable()
                .tab_stop(true)
                .flex()
                .map(|back| direction.row(back))
                .items_center()
                .gap(px(4.0))
                .h(px(28.0))
                .px(px(8.0))
                .rounded(px(6.0))
                .cursor_pointer()
                .hover(move |style| style.bg(hover))
                .type_(Type::Body)
                .text_color(neutral.foreground_muted)
                .child(glyph(
                    match direction {
                        ReadingDirection::LeftToRight => Glyph::ChevronLeft,
                        ReadingDirection::RightToLeft => Glyph::ChevronRight,
                    },
                    14.0,
                    neutral.foreground_muted,
                ))
                .child(shell.words.settings_frame().back())
                .on_click(cx.listener(move |this, _event, window, cx| {
                    this.file_back(instance, window, cx);
                })),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_left()
                .debug_selector(|| "code-file-path".to_owned())
                .truncate()
                .text_ellipsis_start()
                .type_(Type::Mono)
                .text_color(neutral.foreground_muted)
                .child(viewer.path.as_str().to_owned()),
        )
        .children(super::panels_view::side_control(shell, viewer, tokens, cx))
        .children(viewer.chosen.map(|chosen| {
            vessel_app_kit::button(
                "code-add-to-chat",
                super::search::chosen_words(shell, chosen),
                true,
                tokens,
            )
            .on_click(cx.listener(|this, _event, window, cx| {
                this.add_lines_to_chat(window, cx);
            }))
        }))
}

/// The lines of a file shown read-only (a phone's width, a binary, more
/// than the editable size).
fn read_only_body(
    shell: &Shell,
    viewer: &Viewer,
    tokens: &Tokens,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    let labels = shell.words.file_browser();
    match &viewer.text {
        Shown::Loading => localized_note(shell, labels.loading(), tokens).into_any_element(),
        Shown::Binary => localized_note(shell, labels.binary(), tokens).into_any_element(),
        Shown::Failed(why) => failed(
            labels.read_failed(),
            why,
            16.0,
            tokens,
            shell.reading_direction(),
        )
        .into_any_element(),
        Shown::Text { .. } => viewer
            .list
            .element(
                cx.processor(|shell: &mut Shell, index: usize, _window, cx| {
                    let tokens = vessel_app_kit::tokens(cx);
                    code_line(shell, index, &tokens, cx)
                }),
            )
            .into_any_element(),
    }
}

/// Line `index` of the file shown: its number, its text coloured.
fn code_line(
    shell: &Shell,
    index: usize,
    tokens: &Tokens,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    let Some(Shown::Text {
        lines,
        states,
        more,
    }) = shell
        .areas
        .workspace
        .code
        .files
        .viewer
        .as_ref()
        .map(|viewer| &viewer.text)
    else {
        return div().into_any_element();
    };
    let neutral = tokens.neutral;
    let Some(text) = lines.get(index) else {
        return if *more {
            localized_note(shell, shell.words.file_browser().file_continues(), tokens)
                .into_any_element()
        } else {
            div().into_any_element()
        };
    };
    let path = shell
        .areas
        .workspace
        .code
        .files
        .viewer
        .as_ref()
        .map_or("", |viewer| viewer.path.as_str());
    let language = language_of(path);
    let state = states.get(index).copied().unwrap_or_default();
    let (runs, _) = tokenize(text, language, state);
    let colours = CodeTokens::of(tokens.scheme);
    let highlights = runs.into_iter().filter_map(|token| {
        let colour = match token.kind? {
            TokenKind::Keyword | TokenKind::Tag => colours.keyword,
            TokenKind::String => colours.string,
            TokenKind::Comment => colours.comment,
            TokenKind::Number => colours.number,
            TokenKind::Constant => colours.constant,
            TokenKind::Function => colours.function,
        };
        Some((
            token.range,
            HighlightStyle {
                color: Some(colour),
                ..HighlightStyle::default()
            },
        ))
    });
    let styled = StyledText::new(SharedString::from(text.clone())).with_highlights(highlights);
    let chosen = shell
        .areas
        .workspace
        .code
        .files
        .viewer
        .as_ref()
        .and_then(|viewer| viewer.chosen)
        .is_some_and(|(first, last)| (first..=last).contains(&index));
    line_frame(index, chosen, tokens, cx)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_color(neutral.foreground)
                .child(styled),
        )
        .into_any_element()
}

/// A line's frame: the number column (muted, right-aligned; a click
/// chooses the line, Shift extends the choice), mono 12 on 20, wrapped; a
/// chosen line on the second surface.
fn line_frame(index: usize, chosen: bool, tokens: &Tokens, cx: &mut Context<'_, Shell>) -> Div {
    let neutral = tokens.neutral;
    div()
        .w_full()
        .flex()
        .flex_row()
        .gap(px(12.0))
        .px(px(8.0))
        .type_(Type::Mono)
        .when(chosen, |line| line.bg(neutral.surface2))
        .child(
            div()
                .id(("code-line", index))
                .w(px(36.0))
                .flex_none()
                .text_right()
                .cursor_pointer()
                .text_color(if chosen {
                    neutral.foreground
                } else {
                    neutral.foreground_extra_muted
                })
                .hover(move |style| style.text_color(neutral.foreground))
                .child(index.saturating_add(1).to_string())
                .on_click(cx.listener(move |this, event: &ClickEvent, _window, cx| {
                    this.choose_line(index, event.modifiers().shift, cx);
                })),
        )
}

/// A read that failed: the panel's sentence, the node's reason under it.
pub(super) fn failed(
    sentence: &'static str,
    reason: &str,
    inset: f32,
    tokens: &Tokens,
    direction: ReadingDirection,
) -> Div {
    let neutral = tokens.neutral;
    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .pl(px(inset))
        .pr(px(16.0))
        .py(px(12.0))
        .child(
            div()
                .type_(Type::Body)
                .text_color(neutral.foreground)
                .map(|heading| direction.align(heading))
                .child(sentence),
        )
        .child(
            div()
                .type_(Type::Meta)
                .text_color(neutral.foreground_muted)
                .child(reason.to_owned()),
        )
}

impl Shell {
    /// Choose line `index` of the viewed file; with Shift, from the line
    /// chosen first to this one; a second click on the only line chosen
    /// lets it go.
    fn choose_line(&mut self, index: usize, extend: bool, cx: &mut Context<'_, Self>) {
        if let Some(viewer) = self.areas.workspace.code.files.viewer.as_mut() {
            viewer.chosen = match viewer.chosen {
                Some((first, _)) if extend => Some((first.min(index), first.max(index))),
                Some((first, last)) if first == index && last == index => None,
                Some(_) | None => Some((index, index)),
            };
        }
        cx.notify();
    }
}
