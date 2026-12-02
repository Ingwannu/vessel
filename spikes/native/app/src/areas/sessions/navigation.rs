//! Session navigation resolves node identity before following an existing log.
use crate::shell::Shell;
use tokio::sync::oneshot;
use vessel_app_kit::ui::{Context, Window};
use vessel_app_link::{
    Command,
    sessions::{Answer, Ask, Failure},
};
use vessel_app_view::connection::ConnectionContext;
use vessel_app_view::sessions::{
    NavigationPurpose, NavigationTarget, NavigationTicket, SessionAddress,
};
use vessel_proto::SessionId;
impl Shell {
    /// Open a session by authenticated node identity after its host is ready.
    pub(crate) fn open_session_address(
        &mut self,
        address: SessionAddress,
        cx: &mut Context<'_, Self>,
    ) {
        let _ticket = self.navigate_session(
            NavigationTarget::Address(address),
            NavigationPurpose::Open,
            None,
            cx,
        );
    }
    /// Open a recorded chat through the connection that supplied its ID.
    /// Keep the source view on screen until the receipt is consumed.
    pub(crate) fn open_session_on_connection(
        &mut self,
        context: ConnectionContext,
        session: SessionId,
        cx: &mut Context<'_, Self>,
    ) -> Option<(NavigationTicket, oneshot::Sender<()>)> {
        let (cancel, cancelled) = oneshot::channel();
        let ticket = self.navigate_session(
            NavigationTarget::Admitted { context, session },
            NavigationPurpose::Open,
            Some(cancelled),
            cx,
        )?;
        Some((ticket, cancel))
    }

    /// Resolve the current saved host before generating a credential-free link.
    pub(crate) fn copy_session_link(&mut self, cx: &mut Context<'_, Self>) {
        let Some(open) = &self.areas.session.open else {
            return;
        };
        let Ok(host) = vessel_app_view::machine_book::Name::parse(&open.machine) else {
            self.notice = Some(self.words.sessions().navigation_refused().to_owned());
            cx.notify();
            return;
        };
        let _ticket = self.navigate_session(
            NavigationTarget::Host {
                host,
                session: open.session,
            },
            NavigationPurpose::CopyLink,
            None,
            cx,
        );
    }

    /// Copy a listed session's link using the node captured by its row.
    pub(super) fn copy_session_history_link(
        &mut self,
        address: SessionAddress,
        cx: &mut Context<'_, Self>,
    ) {
        let _ticket = self.navigate_session(
            NavigationTarget::Address(address),
            NavigationPurpose::CopyLink,
            None,
            cx,
        );
    }

    fn navigate_session(
        &mut self,
        target: NavigationTarget,
        purpose: NavigationPurpose,
        cancel: Option<oneshot::Receiver<()>>,
        cx: &mut Context<'_, Self>,
    ) -> Option<NavigationTicket> {
        self.stop_history_navigation();
        let Some(ticket) = self.areas.sessions.navigation.begin(purpose) else {
            if cancel.is_none() {
                self.notice = Some(self.words.sessions().navigation_busy().to_owned());
            }
            cx.notify();
            return None;
        };
        self.areas.sessions.pending_open = None;
        self.command(Command::Sessions(Ask {
            ticket,
            target,
            cancel,
        }));
        cx.notify();
        Some(ticket)
    }
    pub(crate) fn sessions_navigation_answer(
        &mut self,
        answer: Answer,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(purpose) = self.areas.sessions.navigation.finish(answer.ticket) else {
            return;
        };
        match answer.result {
            Ok(located) => match purpose {
                NavigationPurpose::Open => {
                    self.areas.sessions.pending_open = Some((answer.ticket, located));
                }
                NavigationPurpose::CopyLink => {
                    let link = vessel_app_view::desktop::NavigationTarget::Session {
                        node: located.address.node,
                        session: located.address.session,
                    }
                    .to_url();
                    cx.write_to_clipboard(vessel_app_kit::ui::ClipboardItem::new_string(link));
                    self.toast_copied(self.words.sessions().copied_link_label(), cx);
                }
            },
            Err(failure) => self.session_navigation_failure(answer.ticket, failure),
        }
        cx.notify();
    }
    /// Window-dependent focus occurs only after the correlated lookup succeeded.
    pub(crate) fn settle_sessions(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let Some((ticket, located)) = self.areas.sessions.pending_open.take() else {
            return;
        };
        match located.into_open() {
            Ok((card, binding)) => {
                if binding.on_original_connection() && self.route == crate::routes::Route::Schedules
                {
                    // Keep the run history open on failure. On success its
                    // dialog must release focus before the chat takes it.
                    crate::areas::schedules::leaving(
                        crate::routes::Route::Session,
                        self,
                        window,
                        cx,
                    );
                }
                let mut open = crate::areas::session::Open::of(&card);
                open.binding = Some(binding);
                self.open_session(open, window, cx);
            }
            Err(failure) => self.session_navigation_failure(ticket, failure),
        }
    }

    fn session_navigation_failure(&mut self, ticket: NavigationTicket, failure: Failure) {
        if !self.history_navigation_failed(ticket, failure) {
            self.notice = Some(self.session_navigation_words(failure).to_owned());
        }
    }
    pub(crate) fn session_navigation_words(&self, failure: Failure) -> &'static str {
        let words = self.words.sessions();
        match failure {
            Failure::Offline => words.navigation_offline(),
            Failure::AdmissionUnavailable => words.navigation_original_unavailable(),
            Failure::Refused(_) | Failure::InvalidHost | Failure::WrongSession => {
                words.navigation_refused()
            }
            Failure::TimedOut => words.navigation_timeout(),
            Failure::Busy => words.navigation_busy(),
        }
    }

    pub(crate) fn cancel_session_navigation_request(&mut self, ticket: NavigationTicket) {
        let area = &mut self.areas.sessions;
        let _cancelled = area.navigation.finish(ticket);
        if area
            .pending_open
            .as_ref()
            .is_some_and(|(pending, _)| *pending == ticket)
        {
            area.pending_open = None;
        }
    }
    /// A manual route/session change revokes any older pending deep link.
    pub(crate) fn cancel_session_navigation(&mut self) {
        self.stop_history_navigation();
        self.cancel_queued_session_notice();
        self.areas.sessions.lifecycle.navigation_changed();
        self.areas.sessions.navigation.cancel();
        self.areas.sessions.pending_open = None;
    }
}

#[cfg(test)]
#[path = "navigation/admitted_tests.rs"]
mod admitted_tests;
