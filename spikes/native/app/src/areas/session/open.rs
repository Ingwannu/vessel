//! The visible session identity shared by navigation and session rendering.
use crate::routes::Route;
use vessel_app_kit::ui::{Context, Window};
use vessel_app_link::Command;
use vessel_app_view::{Card, Conversation};
use vessel_app_view::{machine_book::Name, sessions::SessionAddress};
use vessel_proto::SessionId;

/// The session on screen.
#[derive(Debug, Clone)]
pub(crate) struct Open {
    pub(crate) machine: String,
    pub(crate) session: SessionId,
    pub(crate) title: String,
    pub(crate) agent: String,
    pub(crate) structured: bool,
    /// Whether it takes prompts (an ended session shows its conversation
    /// without a composer).
    pub(crate) live: bool,
    /// Fleet metadata hides the archived composer before session.get answers.
    pub(crate) archived_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Deep-link reads retain the authenticated node across alias replacement.
    pub(crate) binding: Option<vessel_app_link::sessions::Binding>,
}

/// The command that opens a session's follow: the binding's
/// `SessionAccess::Follow` when the open has one, otherwise `Open`
/// by book name. The first follow and a reopen after a pause send
/// this, so a replaced node is refused the same way both times.
pub(crate) fn follow_command(open: &Open) -> Command {
    open.binding.clone().map_or_else(
        || Command::Open {
            machine: open.machine.clone(),
            session: open.session,
        },
        |binding| Command::SessionAccess(vessel_app_link::sessions::Access::Follow(binding)),
    )
}

impl Open {
    pub(crate) fn of(card: &Card) -> Self {
        Self {
            machine: card.machine.clone(),
            session: card.session,
            title: card.title.clone(),
            agent: card.agent.clone(),
            structured: card.structured,
            live: card.live,
            archived_at: card.detail.marks.archived_at,
            binding: None,
        }
    }
}

impl crate::shell::Shell {
    /// Read only the originally admitted owner of this exact legacy open target.
    /// Hidden/unbound targets return None; the current Fleet is never authority.
    #[cfg(test)]
    pub(crate) fn opened_session_address(
        &self,
        host: &Name,
        session: SessionId,
    ) -> Option<SessionAddress> {
        let open = self.areas.session.open.as_ref()?;
        if open.machine != host.as_str() || open.session != session {
            return None;
        }
        open.binding.as_ref().map(|binding| binding.address)
    }
    /// Show a session's conversation, following it.
    pub(super) fn follow(&mut self, open: Open, cx: &mut Context<'_, Self>) {
        self.creation_departing();
        self.workspace_title_departing();
        self.conversation_opened(&open, cx);
        let view = &mut self.areas.session;
        view.conversation = Conversation::default();
        view.entries.reset(0);
        if !self.terminal_follow(&open, cx) {
            return;
        }
        self.command(follow_command(&open));
        self.areas.session.open = Some(open);
        self.route = Route::Session;
        #[cfg(not(target_arch = "wasm32"))]
        self.observe_reopened_prompt(cx);
        cx.notify();
    }
}

impl crate::shell::Shell {
    /// A new or reopened conversation must retain its original authenticated
    /// node before a desktop link can gain local authority.
    pub(super) fn bind_session_host(
        &mut self,
        open: &mut Open,
        cx: &mut Context<'_, Self>,
    ) -> bool {
        if open.binding.is_none()
            && let Some(node) = self
                .fleet
                .machines
                .iter()
                .find(|machine| machine.name == open.machine)
                .and_then(|machine| machine.node)
        {
            let Ok(host) = Name::parse(&open.machine) else {
                self.notice = Some(self.words.sessions().navigation_refused().to_owned());
                cx.notify();
                return false;
            };
            open.binding = Some(vessel_app_link::sessions::Binding::for_address(
                host,
                SessionAddress {
                    node,
                    session: open.session,
                },
            ));
        }
        true
    }

    /// Open a session from a card or row and restore its retained input focus.
    pub(crate) fn open_session(
        &mut self,
        mut open: Open,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if !self.bind_session_host(&mut open, cx) {
            return;
        }
        self.cancel_session_navigation();
        // Track P: the session composer swaps the draft it holds.
        self.composer_switched(open.session, window, cx);
        self.areas.session.pending = None;
        self.areas.session.resuming = None;
        self.areas.session.resume_error = None;
        self.follow(open, cx);
        let placeholder = crate::areas::settings::session_placeholder(self);
        self.areas
            .session
            .composer
            .set_placeholder(&placeholder, window, cx);
        self.restore_reopened_workspace_input(window, cx);
    }
}
