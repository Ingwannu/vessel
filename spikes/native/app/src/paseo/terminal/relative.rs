//! The retained Terminal page's keyboard adapter. Matching stops before the
//! PTY sees a reserved chord, and the worker resolves each move in tab order.

use gpui::{AnyView, App, Context, Global, KeyDownEvent, Keystroke, Modifiers, WeakEntity, Window};
use vessel_app_view::layout::{Direction, LayoutAction};
use vessel_app_view::shortcuts::{Platform, code_of};

use super::Page;
use super::worker::Action;

/// The application-wide keyboard dispatcher owns bindings and explicit unassignments.
#[derive(Debug)]
pub(in crate::paseo) struct DesktopTerminalKeyboard;

impl Global for DesktopTerminalKeyboard {}

/// Dispatch a keyboard tab action using the same workspace owner as a click.
#[must_use]
pub(in crate::paseo) fn terminal_tab_action(
    view: &AnyView,
    action: LayoutAction,
    cx: &mut App,
) -> bool {
    view.clone()
        .downcast::<Page>()
        .is_ok_and(|terminal| terminal.update(cx, |page, cx| page.navigate(action, cx)))
}

/// Identify terminal keyboard focus without treating other controls as a PTY.
#[must_use]
pub(in crate::paseo) fn terminal_tab_focused(view: &AnyView, window: &Window, cx: &App) -> bool {
    view.clone().downcast::<Page>().is_ok_and(|terminal| {
        let page = terminal.read(cx);
        page.state.workspace == page.workspace
            && page.state.selected.is_some()
            && page.focus.is_focused(window)
    })
}

pub(super) fn capture(
    page: WeakEntity<Page>,
) -> impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static {
    move |event, window, cx| {
        if cx.has_global::<DesktopTerminalKeyboard>() || event.prefer_character_input {
            return;
        }
        let Some(direction) =
            relative_key(&event.keystroke, window.modifiers(), Platform::native())
        else {
            return;
        };
        if let Some(page) = page.upgrade() {
            let view = AnyView::from(page);
            if terminal_tab_action(&view, LayoutAction::StepTab(direction), cx)
                || terminal_tab_focused(&view, window, cx)
            {
                cx.stop_propagation();
            }
        }
    }
}

impl Page {
    fn navigate(&mut self, action: LayoutAction, cx: &mut Context<'_, Self>) -> bool {
        if self.confirm.is_some()
            || self.state.workspace != self.workspace
            || self.state.generation.is_none()
        {
            return false;
        }
        let count = self.state.tabs.len();
        let navigation = match action {
            LayoutAction::StepTab(direction) if count > 1 => Navigation::Step(direction),
            LayoutAction::JumpTab(index) if index.get() < count => Navigation::Jump(index.get()),
            LayoutAction::StepTab(_)
            | LayoutAction::JumpTab(_)
            | LayoutAction::NewTab
            | LayoutAction::Close(_)
            | LayoutAction::Split(_)
            | LayoutAction::Focus(_)
            | LayoutAction::Move(_)
            | LayoutAction::ClosePane
            | LayoutAction::ToggleFocus => return false,
        };
        if !self.action(Action::Navigate(navigation), cx) {
            return false;
        }
        self.focus_next = true;
        cx.notify();
        true
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) enum Navigation {
    Step(Direction),
    Jump(usize),
}

impl Navigation {
    /// Resolve only inside the selected workspace's current tab order.
    pub(super) fn index(self, count: usize, current: Option<usize>) -> Option<usize> {
        if count == 0 {
            return None;
        }
        let last = count.saturating_sub(1);
        match (self, current) {
            (Self::Jump(index), _) => (index < count).then_some(index),
            (Self::Step(_), None) => Some(0),
            (Self::Step(Direction::Left | Direction::Up), Some(0)) => Some(last),
            (Self::Step(Direction::Left | Direction::Up), Some(index)) => {
                Some(index.saturating_sub(1))
            }
            (Self::Step(Direction::Right | Direction::Down), Some(index)) => {
                Some(if index == last {
                    0
                } else {
                    index.saturating_add(1)
                })
            }
        }
    }
}

fn relative_key(stroke: &Keystroke, held: Modifiers, platform: Platform) -> Option<Direction> {
    let modifiers = stroke.modifiers;
    let binding = match platform {
        Platform::Mac => modifiers.platform && !modifiers.alt,
        Platform::Other => modifiers.alt && !modifiers.platform,
    };
    if !binding || modifiers.control || modifiers.function {
        return None;
    }
    // GPUI may fold Shift into a brace on Linux and Windows. The window still
    // tracks the physical modifier independently of the normalized keystroke.
    if !(modifiers.shift || held.shift) {
        return None;
    }
    match code_of(&stroke.key).as_str() {
        "BracketLeft" => Some(Direction::Left),
        "BracketRight" => Some(Direction::Right),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{Direction, Keystroke, Modifiers, Navigation, Platform, relative_key};

    fn stroke(key: &str, modifiers: Modifiers) -> Keystroke {
        Keystroke {
            key: key.to_owned(),
            modifiers,
            key_char: None,
        }
    }

    #[test]
    fn modifiers_are_platform_specific_and_exact() {
        let command = Modifiers {
            platform: true,
            shift: true,
            ..Modifiers::default()
        };
        let alt = Modifiers {
            alt: true,
            shift: true,
            ..Modifiers::default()
        };
        assert_eq!(
            relative_key(&stroke("[", command), command, Platform::Mac),
            Some(Direction::Left)
        );
        assert_eq!(
            relative_key(&stroke("}", alt), alt, Platform::Other),
            Some(Direction::Right)
        );
        assert_eq!(
            relative_key(&stroke("[", command), command, Platform::Other),
            None
        );
        assert_eq!(relative_key(&stroke("[", alt), alt, Platform::Mac), None);

        let extra = Modifiers {
            control: true,
            ..alt
        };
        assert_eq!(
            relative_key(&stroke("]", extra), extra, Platform::Other),
            None
        );
        let bare = Modifiers {
            shift: false,
            ..alt
        };
        assert_eq!(
            relative_key(&stroke("]", bare), bare, Platform::Other),
            None
        );
    }

    #[test]
    fn gpui_can_fold_shift_into_the_bracket_symbol() {
        let normalized = Modifiers {
            alt: true,
            ..Modifiers::default()
        };
        let held = Modifiers {
            shift: true,
            ..normalized
        };
        let key = stroke("{", normalized);
        assert_eq!(
            relative_key(&key, held, Platform::Other),
            Some(Direction::Left)
        );
        assert_eq!(relative_key(&key, normalized, Platform::Other), None);
    }

    #[test]
    fn navigation_wraps_in_open_tab_order() {
        let previous = Navigation::Step(Direction::Left);
        let next = Navigation::Step(Direction::Right);
        assert_eq!(previous.index(2, Some(1)), Some(0));
        assert_eq!(previous.index(2, Some(0)), Some(1));
        assert_eq!(next.index(2, Some(0)), Some(1));
        assert_eq!(next.index(2, Some(1)), Some(0));
        assert_eq!(Navigation::Jump(1).index(2, Some(0)), Some(1));
        assert_eq!(Navigation::Jump(2).index(2, Some(1)), None);
        assert_eq!(next.index(0, None), None);
    }
}
