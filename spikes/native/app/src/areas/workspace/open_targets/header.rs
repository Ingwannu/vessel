//! The session header's Open (Paseo's `WorkspaceOpenInEditorButton`,
//! `workspace/open-in-editor/button.tsx`, mounted icon-only in its
//! workspace header): a split button whose primary opens the workspace,
//! or the file the Files tab shows at its line, in the preferred target,
//! and whose caret lists the targets ("Choose editor") with a check on the
//! preferred one. Choosing one only makes it the preferred, as Paseo's.
//!
//! Geometry is Paseo's: 26 points tall (28 on a phone), its radius 6, a
//! hairline in `borderAccent` around it and between its parts, each part
//! as wide as tall, `surface2` while hovered or open; the target's icon at
//! 16, the caret's chevron at 16 in the extra-muted ink.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use vessel_app_kit::assets::Glyph;
use vessel_app_kit::picker::{ComboHandlers, ComboHeader, ComboRow, Leading, Side, combobox};
use vessel_app_kit::ui::{
    AnyElement, Context, FluentBuilder as _, InteractiveElement as _, IntoElement as _,
    KeyDownEvent, ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, div, px,
};
use vessel_app_kit::{Tokens, agent_mark, glyph};
use vessel_app_view::connection::ConnectionContext;
use vessel_app_view::open_targets::{Icon, Request, TargetId};
use vessel_app_view::prefs::HeaderChoice;
use vessel_app_view::workspace::file_ticket::FileTicket;
use vessel_proto::{ProjectId, SessionId};

use super::{Origin, artwork, forge};
use crate::shell::Shell;

mod chooser;

/// Paseo's `HEADER_CONTROL_HEIGHT` and, on a phone, `CONTROL_HEIGHTS.sm`.
const HEIGHT: f32 = 26.0;
const HEIGHT_NARROW: f32 = 28.0;

/// Paseo's `borderRadius.md`.
const RADIUS: f32 = 6.0;

/// Paseo's menu bounds (`minWidth` 148, `maxWidth` 176): the list's width.
const LIST_WIDTH: f32 = 176.0;

/// What the header's Open would open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Shown {
    /// The open session's machine.
    pub(crate) machine: String,
    /// The exact session and admission behind the displayed target.
    pub(crate) session: SessionId,
    pub(crate) connection: ConnectionContext,
    /// Its project, which keeps the preferred target.
    pub(crate) project: Option<ProjectId>,
    /// Its folder on this computer.
    pub(crate) root: PathBuf,
    /// The file the Files tab shows, and the line it was opened at.
    pub(crate) file: Option<(PathBuf, Option<u32>)>,
    opening: Option<FileTicket>,
}

impl Shell {
    /// The open session's workspace, when its machine is this computer and
    /// its folder is an absolute path.
    pub(crate) fn shown_workspace(&self) -> Option<Shown> {
        let open = self.areas.session.open.as_ref()?;
        if !self.machine_here(&open.machine) {
            return None;
        }
        let machine = self
            .fleet
            .machines
            .iter()
            .find(|machine| machine.name == open.machine)?;
        let connection = machine.connection_context()?;
        let card = machine
            .sessions
            .iter()
            .find(|card| card.session == open.session)?;
        let root = PathBuf::from(card.detail.cwd.as_deref()?);
        if !root.is_absolute() {
            return None;
        }
        let (file, opening) = self
            .code_shown_file(&connection)
            .map(|(path, line, opening)| ((path, line), opening))
            .unzip();
        Some(Shown {
            machine: open.machine.clone(),
            session: open.session,
            connection,
            project: card.detail.project,
            root,
            file,
            opening,
        })
    }

    /// The primary pressed: open `shown` in `target`.
    pub(in crate::areas::workspace) fn open_shown(
        &self,
        shown: &Shown,
        target: TargetId,
        cx: &mut Context<'_, Self>,
    ) {
        // The control can outlive the file or connection it displayed.
        if self.header_choice(shown) != Some(HeaderChoice::Desktop(target)) {
            return;
        }
        let (file, line) = shown.file.clone().unzip();
        let request = Request {
            folder: shown.root.clone(),
            root: shown.root.clone(),
            file,
            line: line.flatten(),
            column: None,
        };
        self.open_in_target(target, request, Origin::Editor, cx);
    }

    pub(super) fn saved_header_choice(&self, shown: &Shown) -> Option<HeaderChoice> {
        self.prefs
            .settings
            .preferred_editors
            .choice(&shown.machine, shown.project?)
    }

    pub(super) fn header_choice(&self, shown: &Shown) -> Option<HeaderChoice> {
        if self.shown_workspace().as_ref() != Some(shown) {
            return None;
        }
        let targets = &self.areas.workspace.open.listed.get(&shown.root)?.targets;
        primary_choice(
            self.saved_header_choice(shown),
            targets,
            self.cached_forge_offer().as_ref(),
        )
    }
}

fn primary_choice(
    saved: Option<HeaderChoice>,
    desktops: &[TargetId],
    forge: Option<&forge::Offer>,
) -> Option<HeaderChoice> {
    let forge = forge.map(|offer| HeaderChoice::Forge(offer.site()));
    saved
        .filter(|choice| match choice {
            HeaderChoice::Desktop(target) => desktops.contains(target),
            HeaderChoice::Forge(_) => Some(*choice) == forge,
        })
        .or_else(|| desktops.first().copied().map(HeaderChoice::Desktop))
        .or(forge)
}

#[derive(Clone)]
enum Item {
    Desktop(TargetId),
    Forge(Box<forge::Offer>),
}

impl Item {
    fn choice(&self) -> HeaderChoice {
        match self {
            Self::Desktop(target) => HeaderChoice::Desktop(*target),
            Self::Forge(offer) => HeaderChoice::Forge(offer.site()),
        }
    }

    fn label(&self) -> &'static str {
        match self {
            Self::Desktop(target) => target.label(),
            Self::Forge(offer) => offer.site().label(),
        }
    }

    fn leading(&self) -> Leading {
        match self {
            Self::Desktop(target) => match target.icon() {
                Icon::Mark(mark) => Leading::Artwork(artwork(mark)),
                Icon::Folder => Leading::Glyph(Glyph::Folder),
                Icon::Terminal => Leading::Glyph(Glyph::SquareTerminal),
            },
            Self::Forge(_) => Leading::Glyph(Glyph::ExternalLink),
        }
    }

    fn launch(&self, shell: &mut Shell, shown: &Shown, cx: &mut Context<'_, Shell>) {
        match self {
            Self::Desktop(target) => shell.open_shown(shown, *target, cx),
            Self::Forge(offer) => {
                shell.open_header_forge(offer.as_ref().clone(), Some(shown.clone()));
            }
        }
    }
}

pub(super) fn activates(event: &KeyDownEvent) -> bool {
    !event.is_held && matches!(event.keystroke.key.as_str(), "enter" | "space")
}

/// A file's name for the button's words.
fn file_name(file: &Path) -> String {
    file.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The primary's name (Paseo's `accessibilityLabel`): the shown file's
/// name in it when the Files tab shows one, else the workspace.
pub(super) fn primary_name(
    shown: &Shown,
    primary: TargetId,
    words: &vessel_app_view::OpenTargetWords,
) -> String {
    match &shown.file {
        Some((file, _)) => words.open_file_in(&file_name(file), primary),
        None => words.open_workspace_in(primary),
    }
}

/// A target's icon at 16: its mark in its own colours, else Paseo's
/// symbol in the muted ink.
fn icon(target: TargetId, tokens: &Tokens) -> AnyElement {
    let muted = tokens.neutral.foreground_muted;
    match target.icon() {
        Icon::Mark(mark) => agent_mark::agent_mark(
            Some(artwork(mark)),
            agent_mark::Size::Sixteen,
            agent_mark::Space::Compact,
            tokens,
        )
        .into_any_element(),
        Icon::Folder => glyph(Glyph::Folder, 16.0, muted).into_any_element(),
        Icon::Terminal => glyph(Glyph::SquareTerminal, 16.0, muted).into_any_element(),
    }
}

/// The header's Open, when the open session's machine is this computer
/// and something is listed for its folder.
pub(crate) fn open_button(
    shell: &Shell,
    tokens: &Tokens,
    narrow: bool,
    window: &Window,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    let Some(shown) = shell.shown_workspace() else {
        return forge::button(shell, tokens, narrow, cx);
    };
    let Some(targets) = shell
        .open_targets(&shown.root, cx)
        .map(<[TargetId]>::to_vec)
    else {
        return if shell.areas.workspace.open.probe.is_none() {
            forge::button(shell, tokens, narrow, cx)
        } else {
            None
        };
    };
    if targets.is_empty() {
        return forge::button(shell, tokens, narrow, cx);
    }
    let forge = forge::offer(shell, cx);
    let primary = primary_choice(shell.saved_header_choice(&shown), &targets, forge.as_ref())?;
    let items: Vec<_> = targets
        .into_iter()
        .map(Item::Desktop)
        .chain(forge.map(|offer| Item::Forge(Box::new(offer))))
        .collect();
    let item = items.iter().find(|item| item.choice() == primary)?;
    Some(draw_button(
        shell,
        &shown,
        (&items, item),
        tokens,
        narrow,
        window,
        cx,
    ))
}

fn draw_button(
    shell: &Shell,
    shown: &Shown,
    choices: (&[Item], &Item),
    tokens: &Tokens,
    narrow: bool,
    window: &Window,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    let (items, primary) = choices;
    let words = shell.t.lang.open_targets();
    let neutral = tokens.neutral;
    let size = if narrow { HEIGHT_NARROW } else { HEIGHT };
    let hover = neutral.surface2;
    let (name, artwork) = match primary {
        Item::Desktop(target) => (primary_name(shown, *target, words), icon(*target, tokens)),
        Item::Forge(offer) => (
            words.open_on_forge(offer.site().label()),
            glyph(Glyph::ExternalLink, 16.0, neutral.foreground_muted).into_any_element(),
        ),
    };
    let open = &shell.areas.workspace.open;
    let opened = shown.clone();
    let keyed = shown.clone();
    let pointer = primary.clone();
    let keyboard = primary.clone();
    let main = div()
        .id("open-in-editor-primary")
        .track_focus(&open.primary_focus)
        .size(px(size))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .debug_selector(|| "open-in-editor-primary".to_owned())
        // Paseo's `accessibilityLabel` (button.tsx 233-241).
        .role(gpui::Role::Button)
        .aria_label(SharedString::from(name))
        .child(artwork)
        .on_click(cx.listener(move |shell, _event, _window, cx| {
            pointer.launch(shell, &opened, cx);
        }))
        .on_key_down(cx.listener(move |shell, event, _window, cx| {
            if activates(event) {
                keyboard.launch(shell, &keyed, cx);
                cx.stop_propagation();
            }
        }));
    let button = div()
        .flex()
        .flex_row()
        .flex_shrink_0()
        .h(px(size))
        .rounded(px(RADIUS))
        .border_1()
        .border_color(neutral.border_accent)
        .overflow_hidden()
        .child(main)
        .children((items.len() > 1).then(|| chooser_caret(shell, shown, size, tokens, cx)));
    let list = chooser_list(shell, shown, items, primary.choice(), tokens, window, cx);
    div()
        .flex_shrink_0()
        .child(button)
        .children(list)
        .into_any_element()
}

fn chooser_caret(
    shell: &Shell,
    shown: &Shown,
    size: f32,
    tokens: &Tokens,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    let open = &shell.areas.workspace.open;
    let chooser = &open.chooser;
    let expanded = chooser.is_open() && open.chooser_shown.as_ref() == Some(shown);
    let neutral = tokens.neutral;
    let hover = neutral.surface2;
    let clicked = shown.clone();
    let keyed = shown.clone();
    div()
        .id("open-in-editor-caret")
        .track_focus(&open.caret_focus)
        .relative()
        .h_full()
        .w(px(size))
        .flex()
        .items_center()
        .justify_center()
        .border_l_1()
        .border_color(neutral.border_accent)
        .cursor_pointer()
        .when(expanded, |caret| caret.bg(hover))
        .hover(move |style| style.bg(hover))
        .debug_selector(|| "open-in-editor-caret".to_owned())
        .role(gpui::Role::Button)
        .aria_label(shell.t.lang.open_targets().choose_editor)
        .aria_expanded(expanded)
        .child(glyph(
            Glyph::ChevronDown,
            16.0,
            neutral.foreground_extra_muted,
        ))
        .child(chooser.anchor())
        .on_click(cx.listener(move |shell, _event, window, cx| {
            shell.toggle_editor_chooser(&clicked, window, cx);
        }))
        .on_key_down(cx.listener(move |shell, event, window, cx| {
            if activates(event) {
                shell.toggle_editor_chooser(&keyed, window, cx);
                cx.stop_propagation();
            }
        }))
        .into_any_element()
}

/// "Choose editor": the targets with their icons, a check on the
/// preferred; choosing one keeps it and closes the list.
fn chooser_list(
    shell: &Shell,
    shown: &Shown,
    targets: &[Item],
    primary: HeaderChoice,
    tokens: &Tokens,
    window: &Window,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    let chooser = &shell.areas.workspace.open.chooser;
    if !chooser.is_open() || shell.areas.workspace.open.chooser_shown.as_ref() != Some(shown) {
        return None;
    }
    let rows: Vec<ComboRow> = targets
        .iter()
        .map(|target| {
            let mut row = ComboRow::new(target.label());
            row.leading = Some(target.leading());
            row.checked = target.choice() == primary;
            row
        })
        .collect();
    let header = ComboHeader {
        title: None,
        back: false,
        search: false,
        empty: SharedString::default(),
        note: None,
        side: Side::Below,
    };
    let chosen = targets.to_vec();
    let shown = shown.clone();
    let handlers = ComboHandlers {
        state: |shell: &mut Shell| &mut shell.areas.workspace.open.chooser,
        chose: Rc::new(
            move |shell: &mut Shell, index, _window: &mut Window, cx: &mut Context<'_, Shell>| {
                let open = &shell.areas.workspace.open;
                if !open.chooser.is_open()
                    || open.chooser_shown.as_ref() != Some(&shown)
                    || shell.shown_workspace().as_ref() != Some(&shown)
                {
                    return;
                }
                match chosen.get(index) {
                    Some(Item::Desktop(target))
                        if open
                            .listed
                            .get(&shown.root)
                            .is_some_and(|listed| listed.targets.contains(target)) =>
                    {
                        shell.choose_target(&shown.machine, shown.project, *target, cx);
                    }
                    Some(Item::Forge(offer))
                        if shell.cached_forge_offer().as_ref() == Some(offer.as_ref()) =>
                    {
                        shell.choose_header_target(
                            &shown.machine,
                            shown.project,
                            HeaderChoice::Forge(offer.site()),
                            cx,
                        );
                    }
                    Some(Item::Desktop(_) | Item::Forge(_)) | None => {}
                }
                shell.areas.workspace.open.chooser.close();
                shell.areas.workspace.open.chooser_shown = None;
                cx.notify();
            },
        ),
        back: None,
    };
    combobox(
        "open-in-editor-menu",
        chooser,
        &header,
        &rows,
        &handlers,
        LIST_WIDTH,
        tokens,
        window,
        cx,
    )
}
