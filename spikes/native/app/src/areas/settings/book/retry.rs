//! Correlate the selected saved-host retry independently of fleet ticks.

use vessel_app_kit::ui::StatefulInteractiveElement as _;
use vessel_app_kit::ui::{Context, Div, FluentBuilder as _, IntoElement as _, Styled as _, px};
use vessel_app_kit::{Tokens, breakpoint::TOUCH_TARGET, outline_button, settings};
use vessel_app_link::{
    Command,
    machines::{Ask, RetrySelected},
};
use vessel_app_view::devices::Tickets;
use vessel_app_view::machine_book::{Failure, Name};
use vessel_app_view::settings::Section;
use vessel_app_view::{Machine, Reach};

use crate::{routes::Route, shell::Shell};

#[derive(Default)]
pub(super) struct State {
    tickets: Tickets,
    pending: Option<RetrySelected>,
    last: Option<(Name, Result<(), Failure>)>,
}

impl State {
    pub(super) fn clear(&mut self) {
        self.pending = None;
        self.last = None;
    }
}

pub(in crate::areas::settings) fn row(
    shell: &Shell,
    current: &Machine,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, Shell>,
) -> Option<Div> {
    let book = &shell.areas.settings.book;
    let name = &book.entry(&current.name)?.name;
    let pending = book
        .retry
        .pending
        .as_ref()
        .is_some_and(|ask| &ask.machine == name);
    let outcome = book
        .retry
        .last
        .as_ref()
        .filter(|(for_machine, _)| for_machine == name);
    let offline = matches!(current.reach, Reach::Unreachable(_));
    if !offline && !pending && outcome.is_none() {
        return None;
    }
    let words = shell.t.lang.overview();
    let detail = if pending {
        Some(words.retrying_connection.into())
    } else {
        outcome.map(|(_, result)| match result {
            Ok(()) if !offline => words.retry_connection_ok.into(),
            Ok(()) => words.retry_connection_failed.into(),
            Err(failure) => shell.t.lang.machine_book_failure(failure).into(),
        })
    };
    let button = (offline && !pending).then(|| {
        let name = name.clone();
        outline_button(
            "settings-retry-connection",
            words.retry_connection,
            true,
            tokens,
        )
        .when(compact, |button| button.min_h(px(TOUCH_TARGET)))
        .on_click(cx.listener(move |shell, _, _, cx| {
            shell.retry_connection(&name, cx);
        }))
        .into_any_element()
    });
    Some(settings::row_at(
        words.connection_status,
        detail,
        None,
        button,
        true,
        compact,
        tokens,
    ))
}

impl Shell {
    fn retry_connection(&mut self, name: &Name, cx: &mut Context<'_, Self>) {
        if self.route != Route::Settings
            || self.areas.settings.section != Section::Connections
            || !super::super::choices::chosen_machine(self).is_some_and(|current| {
                current.name == name.as_str() && matches!(current.reach, Reach::Unreachable(_))
            })
        {
            return;
        }
        let book = &mut self.areas.settings.book;
        if book.entry(name.as_str()).is_none() || book.retry.pending.is_some() {
            return;
        }
        let Ok(ticket) = book.retry.tickets.next_ticket() else {
            return;
        };
        let request = RetrySelected {
            machine: name.clone(),
            ticket,
        };
        book.retry.pending = Some(request.clone());
        book.retry.last = None;
        self.command(Command::Machines(Ask::RetrySelected(request)));
        cx.notify();
    }

    pub(super) fn connection_retry_answer(
        &mut self,
        request: RetrySelected,
        result: Result<Box<Machine>, Failure>,
        cx: &mut Context<'_, Self>,
    ) {
        let retry = &mut self.areas.settings.book.retry;
        if retry.pending.as_ref() != Some(&request) {
            return;
        }
        retry.pending = None;
        if self.route != Route::Settings
            || self.areas.settings.section != Section::Connections
            || super::super::choices::chosen_machine(self)
                .is_none_or(|selected| selected.name != request.machine.as_str())
        {
            return;
        }
        if let Ok(machine) = &result
            && machine.name != request.machine.as_str()
        {
            return;
        }
        let outcome = match result {
            Ok(machine) => {
                self.machine_retry_snapshot(*machine, cx);
                Ok(())
            }
            Err(failure) => Err(failure),
        };
        self.areas.settings.book.retry.last = Some((request.machine, outcome));
    }
}

#[cfg(test)]
mod tests;
