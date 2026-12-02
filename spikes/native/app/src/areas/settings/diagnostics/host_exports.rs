//! One shareable node report from the diagnostic run already on screen.

use vessel_app_kit::ui::{Context, Div, IntoElement as _, StatefulInteractiveElement as _};
use vessel_app_kit::{Tokens, outline_button, settings};
use vessel_app_link::DeliveryGuard;
use vessel_app_view::connection::{ConnectionContext, MachineKey};
use vessel_app_view::devices::Ticket;
use vessel_app_view::diagnostics::{Problem, Run};
use vessel_proto::diagnostics::{DiagnosticReport, text};

use crate::{routes::Route, shell::Shell};

pub(super) struct Capture {
    pub(super) context: ConnectionContext,
    pub(super) ticket: Ticket,
    pub(super) guard: DeliveryGuard,
}

impl Capture {
    fn report<'a>(&self, run: &'a Run) -> Option<&'a DiagnosticReport> {
        self.guard.validate(&self.context).ok()?;
        run.node_report(&self.context, self.ticket)
    }
}

impl super::State {
    pub(super) fn accept_host_report(
        &mut self,
        machine: &MachineKey,
        capture: Capture,
        report: DiagnosticReport,
    ) {
        let Some(run) = self.run.as_mut() else {
            return;
        };
        let valid = capture.context.machine() == machine
            && capture.context.node() == report.fields().node.id
            && capture.guard.validate(&capture.context).is_ok();
        if !valid {
            let _taken = run.answered(machine, capture.ticket, Err(Problem::Offline));
        } else if run.answered(machine, capture.ticket, Ok(report)) {
            self.host_exports.push(capture);
        }
    }
}

impl Shell {
    fn copy_host_diagnostic(&mut self, ticket: Ticket, cx: &mut Context<'_, Self>) {
        if self.route != Route::Settings {
            return;
        }
        let state = &self.areas.settings.diagnostics;
        let Some(run) = state.run.as_ref() else {
            return;
        };
        let Some(report) = state
            .host_exports
            .iter()
            .find(|capture| capture.ticket == ticket)
            .and_then(|capture| capture.report(run))
        else {
            return;
        };
        self.copy_diagnostic(&text::report(report), cx);
    }
}

pub(super) fn rows(
    shell: &Shell,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, Shell>,
) -> Vec<Div> {
    let state = &shell.areas.settings.diagnostics;
    let words = shell.words.diagnostics();
    let mut available: Vec<_> = state
        .host_exports
        .iter()
        .filter(|capture| capture.guard.validate(&capture.context).is_ok())
        .collect();
    available.sort_by_key(|&capture| capture.context.machine().as_str());
    available
        .into_iter()
        .map(|capture| {
            let ticket = capture.ticket;
            let alias = capture.context.machine().as_str();
            let copy = outline_button(
                format!("settings-host-diagnostic-{ticket}"),
                words.copy_label(),
                true,
                tokens,
            )
            .on_click(cx.listener(move |shell, _event, _window, cx| {
                shell.copy_host_diagnostic(ticket, cx);
            }));
            settings::row_at(
                alias.to_owned(),
                None,
                None,
                Some(copy.into_any_element()),
                true,
                compact,
                tokens,
            )
        })
        .collect()
}

#[cfg(test)]
mod tests;
