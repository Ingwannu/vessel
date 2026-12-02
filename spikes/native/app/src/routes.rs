//! The one place a screen is registered: its route, what draws it, and
//! whether the sidebar lists it. Adding an area is a module in `areas/`,
//! its state in `areas::Areas`, and one line in each match below.

use vessel_app_kit::Tokens;
use vessel_app_kit::ui::{AnyElement, Context, IntoElement as _, Window};

use crate::areas;
use crate::shell::Shell;

/// What fills the frame beside the sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Route {
    /// A new conversation: the composer, with its pickers.
    Draft,
    /// The board's lanes.
    Board,
    /// Chronological session history, including archived sessions.
    Sessions,
    /// Ended and archived sessions.
    Archive,
    /// One session's conversation.
    Session,
    /// Independently registered workspace, including one without sessions.
    Workspace,
    /// Adding a machine by pairing.
    Pair,
    /// Scheduled work across the connected fleet.
    Schedules,
    /// Settings: its sections listed in the sidebar's place, the chosen
    /// one beside them (`areas/settings`).
    Settings,
    /// A plugin's screen (`areas/plugin_screen`, ADR 0115 "Surfaces"):
    /// which one is that area's state.
    Plugin,
}

impl Route {
    /// The routes the sidebar lists at its top, in order (a session is
    /// reached from its row, pairing from the foot).
    pub(crate) const NAV: [Self; 4] = [Self::Draft, Self::Board, Self::Sessions, Self::Archive];

    /// Its name in the sidebar.
    pub(crate) fn label(
        self,
        t: &vessel_app_view::Text,
        words: &'static vessel_app_view::localization::Translator,
    ) -> &'static str {
        match self {
            Self::Draft => words.shell_nav().new_session(),
            Self::Board => words.shell_nav().board(),
            Self::Sessions => words.sidebar().history(),
            Self::Archive => words.shell_nav().archive(),
            // A plugin screen names itself in its own header.
            Self::Session | Self::Workspace | Self::Plugin => t.app,
            Self::Pair => words.settings_frame().add_machine(),
            Self::Schedules => words.sidebar().schedules(),
            Self::Settings => words.settings_frame().title(),
        }
    }
}

/// Draw `route`.
pub(crate) fn render(
    route: Route,
    shell: &Shell,
    tokens: &Tokens,
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    match route {
        Route::Draft => areas::draft::render(shell, tokens, window, cx).into_any_element(),
        // The archive is a dialog over the board.
        Route::Board | Route::Archive => areas::board::render(shell, tokens, window, cx),
        Route::Sessions => areas::sessions::render(shell, tokens, window, cx),
        Route::Workspace => areas::workspace::render_directory_entry(shell, tokens, cx),
        Route::Session => areas::session::render(shell, tokens, window, cx).into_any_element(),
        Route::Pair => areas::pair::render(shell, tokens, window, cx).into_any_element(),
        Route::Schedules => areas::schedules::render(shell, tokens, window, cx),
        Route::Settings => areas::settings::render(shell, tokens, window, cx).into_any_element(),
        Route::Plugin => areas::plugin_screen::render(shell, tokens, window, cx),
    }
}

/// What stands in the sidebar's place on a wide window: its content kept
/// between frames as a region (`crate::region`), in its resizable frame.
pub(crate) fn sidebar(
    shell: &Shell,
    tokens: &Tokens,
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    let region = shell.areas.regions.sidebar.as_ref();
    let inner = crate::region::place(region, sidebar_inner, shell, tokens, window, cx);
    areas::sidebar::frame(shell, inner, tokens, window, cx).into_any_element()
}

/// The sidebar's content beside the shell's route.
pub(crate) fn sidebar_inner(
    shell: &Shell,
    tokens: &Tokens,
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    match shell.route {
        Route::Settings => areas::settings::sidebar(shell, tokens, cx).into_any_element(),
        Route::Draft
        | Route::Board
        | Route::Sessions
        | Route::Schedules
        | Route::Archive
        | Route::Session
        | Route::Pair
        | Route::Workspace
        | Route::Plugin => {
            areas::sidebar::render(shell, tokens, false, window, cx).into_any_element()
        }
    }
}

/// What arriving at `route` does (focus its field, settle its choices).
pub(crate) fn arrive(
    route: Route,
    shell: &mut Shell,
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) {
    areas::schedules::leaving(route, shell, window, cx);
    areas::shortcuts::navigation_changed(shell);
    match route {
        Route::Draft => areas::draft::arrive(shell, window, cx),
        Route::Pair => areas::pair::arrive(shell, window, cx),
        Route::Archive => areas::archive::arrive(shell, window, cx),
        Route::Sessions => areas::sessions::arrive(shell, window, cx),
        Route::Schedules => areas::schedules::arrive(shell, cx),
        Route::Board | Route::Session | Route::Settings | Route::Workspace | Route::Plugin => {}
    }
}

#[cfg(test)]
mod tests {
    use super::Route;
    use vessel_app_view::Lang;
    use vessel_app_view::localization::{Locale, Translator};

    #[test]
    fn shell_navigation_uses_the_active_catalog_with_legacy_english_text() {
        let legacy = Lang::En.text();
        for (tag, expected) in [
            ("en", ["New session", "Board", "Sessions", "Archive"]),
            ("ko", ["새 세션", "보드", "세션", "아카이브"]),
            ("es", ["Nueva sesión", "Tablero", "Sesiones", "Archivo"]),
            (
                "fr",
                ["Nouvelle session", "Tableau", "Sessions", "Archives"],
            ),
        ] {
            let words = Translator::get(Locale::from_tag(tag).unwrap()).unwrap();
            assert_eq!(Route::NAV.map(|route| route.label(legacy, words)), expected);
        }
    }
}
