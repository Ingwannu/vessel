//! The app's areas, one module each, and the state each keeps. A worker
//! adding an area adds its module here and its state to [`Areas`], its
//! route in `routes.rs`, and touches nothing else of another area's.
//!
//! An area's module holds its state type, its `impl Shell` block for what
//! a person does there (methods on the shell, so a click can reach the
//! link and the fleet), and its `render`. What a screen means lives in the
//! `view` crate; what it asks of nodes in `link`; its words in `view`'s
//! text table; its controls in `kit`.

pub(crate) mod about;
pub(crate) mod archive;
pub(crate) mod board;
pub(crate) mod common;
pub(crate) mod composer;
pub(crate) mod composer_shell;
pub(crate) mod conversation;
pub(crate) mod draft;
pub(crate) mod edge;
pub(crate) mod git;
pub(crate) mod import;
pub(crate) mod labels;
pub(crate) mod layout;
pub(crate) mod notify;
pub(crate) mod onboarding;
pub(crate) mod pair;
pub(crate) mod palette;
pub(crate) mod plugin_items;
pub(crate) mod plugin_screen;
pub(crate) mod presence;
pub(crate) mod pulls;
pub(crate) mod schedules;
pub(crate) mod session;
#[cfg(test)]
pub(crate) mod session_lifecycle;
pub(crate) mod sessions;
pub(crate) mod settings;
pub(crate) mod shortcuts;
pub(crate) mod sidebar;
pub(crate) mod terminal;
pub(crate) mod terminal_profiles;
pub(crate) mod terminal_tabs;
pub(crate) mod toasts;
pub(crate) mod usage;
pub(crate) mod workspace;

use vessel_app_kit::ui::{Context, Window};
use vessel_proto::{EventRecord, SessionId};

use crate::shell::Shell;

/// Every area's state.
pub(crate) struct Areas {
    pub(crate) usage: usage::State,
    pub(crate) schedules: schedules::Area,
    pub(crate) import: import::ImportArea,
    pub(crate) about: about::AboutState,
    pub(crate) draft: draft::Draft,
    pub(crate) session: session::SessionView,
    pub(crate) sessions: sessions::SessionsArea,
    pub(crate) pair: pair::Pairing,
    pub(crate) onboarding: onboarding::State,
    pub(crate) conversation: conversation::ConversationArea,
    pub(crate) settings: settings::SettingsState,
    pub(crate) workspace: workspace::Workspace,
    pub(crate) git: git::GitArea,
    pub(crate) labels: labels::Labels,
    pub(crate) layout: layout::LayoutArea,
    // Sole future resource owner; legacy globals remain product-only until cutover.
    #[cfg(test)]
    pub(crate) session_residents: layout::residents::SessionResidents,
    pub(crate) pulls: pulls::PullsArea,
    pub(crate) board: board::BoardArea,
    pub(crate) palette: palette::PaletteArea,
    pub(crate) shortcuts: shortcuts::ShortcutListener,
    pub(crate) sidebar: sidebar::SidebarState,
    /// The toasts on screen.
    pub(crate) toasts: vessel_app_view::toasts::Toasts,
    /// Track P's: a running session's option changes in flight.
    pub(crate) composer: composer::ComposerArea,
    /// Editor-independent surface policy for each existing draft owner.
    pub(crate) composer_shell: composer_shell::ComposerShellArea,
    /// The parts drawn as views of their own (`crate::region`).
    pub(crate) regions: crate::region::Regions,
    /// A terminal session's screen (ADR 0073).
    pub(crate) terminal: terminal::TerminalArea,
    /// A workspace's shells as tabs (TRACKER 481, 482).
    pub(crate) terminal_tabs: terminal_tabs::TerminalTabs,
    /// Every machine's terminal profiles and Settings › Terminals (ADR 0117).
    pub(crate) terminal_profiles: terminal_profiles::State,
    /// The system's notifications, the notice sound and the title's
    /// count (ADR 0114).
    pub(crate) notify: notify::NotifyArea,
    /// Every machine's plugin catalog and its watcher (ADR 0115).
    pub(crate) plugin_catalogs: vessel_app_view::plugins::Catalogs,
    /// The open plugin screen (ADR 0115, "Surfaces").
    pub(crate) plugin_screen: plugin_screen::ScreenArea,
    /// This window's presence on every machine (`push.presence`).
    pub(crate) presence: presence::PresenceArea,
}

impl Areas {
    pub(crate) fn new(
        general: settings::PreparedGeneral,
        window: &mut Window,
        cx: &mut Context<'_, Shell>,
    ) -> Self {
        // Keep native IO in the production constructor; isolated tests and the
        // browser receive an explicit in-memory document through the same path.
        #[cfg(not(target_arch = "wasm32"))]
        let drafts = vessel_app_link::drafts::load();
        #[cfg(target_arch = "wasm32")]
        let drafts = vessel_app_view::composer::drafts::Drafts::default();
        let mut areas = Self::with_drafts(general, drafts, window, cx);
        composer::restore_local(&mut areas);
        areas
    }

    /// Accept decoded drafts explicitly so UI tests do not read user state.
    pub(crate) fn with_drafts(
        general: settings::PreparedGeneral,
        drafts: vessel_app_view::composer::drafts::Drafts,
        window: &mut Window,
        cx: &mut Context<'_, Shell>,
    ) -> Self {
        let mut areas = Self {
            usage: usage::State::new(window, cx),
            schedules: schedules::Area::new(window, cx),
            import: import::ImportArea::new(window, cx),
            about: about::AboutState::new(cx),
            draft: draft::Draft::new(window, cx),
            session: session::SessionView::new(window, cx),
            sessions: sessions::SessionsArea::new(window, cx),
            pair: pair::Pairing::new(window, cx),
            onboarding: onboarding::State::new(cx),
            conversation: conversation::ConversationArea::new(cx),
            settings: settings::SettingsState::new(general, window, cx),
            workspace: workspace::Workspace::new(window, cx),
            git: git::GitArea::new(window, cx),
            labels: labels::Labels::new(window, cx),
            layout: layout::LayoutArea::new(cx),
            #[cfg(test)]
            session_residents: layout::residents::SessionResidents::new(),
            pulls: pulls::PullsArea::new(window, cx),
            board: board::BoardArea::new(window, cx),
            palette: palette::PaletteArea::new(window, cx),
            shortcuts: shortcuts::ShortcutListener::new(window, cx),
            sidebar: sidebar::SidebarState::new(window, cx),
            toasts: vessel_app_view::toasts::Toasts::default(),
            composer: composer::ComposerArea::new(cx),
            composer_shell: composer_shell::ComposerShellArea::default(),
            regions: crate::region::Regions::default(),
            terminal: terminal::TerminalArea::new(cx),
            terminal_tabs: terminal_tabs::TerminalTabs::new(cx),
            terminal_profiles: terminal_profiles::State::new(window, cx),
            notify: notify::NotifyArea::new(window, cx),
            plugin_catalogs: vessel_app_view::plugins::Catalogs::default(),
            plugin_screen: plugin_screen::ScreenArea::new(window, cx),
            presence: presence::PresenceArea::new(window, cx),
        };
        // Track P: the composers' drafts read back, and kept as typed.
        composer::keep_drafts(&mut areas, drafts, window, cx);
        areas
    }
}

/// Whether a batch of records needs the shell drawn again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Redraw {
    /// Something the shell draws may have changed.
    Shell,
    /// Only the shown terminal's output: its grid view, which the terminal
    /// area notifies by itself, is all that changed (ADR 0073).
    GridAlone,
}

impl Shell {
    /// A batch of the followed session's records: the session area, the
    /// conversation and the terminal take it, and the session's reported
    /// `/` commands are kept for its agent (track P). Here, not in
    /// `shell.rs`, which is at its 500 lines.
    pub(crate) fn link_records(
        &mut self,
        session: &SessionId,
        records: &[EventRecord],
        cx: &mut Context<'_, Self>,
    ) -> Redraw {
        self.records(session, records, cx);
        // Track P: a session's reported `/` commands kept for its agent,
        // and a composer's files waiting on their prompt's records.
        self.offers_commands_seen();
        self.composer_files_seen(cx);
        if self.terminal_output_only(session, records) {
            Redraw::GridAlone
        } else {
            Redraw::Shell
        }
    }
}
