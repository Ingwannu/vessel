//! The desktop walkthrough joins client-local completion to the shell's
//! hydrated fleet and project lists. The model decides once per launch, so
//! later project changes cannot interrupt the person or reopen a dismissed wizard.

mod draw;
#[cfg(test)]
mod tests;

pub(crate) use draw::{general_row, render, resume_bar};

use chrono::Utc;
use vessel_app_kit::DialogState;
use vessel_app_kit::ui::{Context, Window};
use vessel_app_link::Command;
use vessel_app_view::board::Reach;
use vessel_app_view::onboarding::{
    Advance, Client, CompletedAt, Completion, MachineFacts, Onboarding, Open, Phase, Projects,
    Remember, SetupRecord, Step, Visit,
};
use vessel_app_view::prefs::Kept;
use vessel_app_view::settings::Section;

use crate::areas::draft;
use crate::routes::Route;
use crate::shell::Shell;

const DESKTOP: bool = !cfg!(any(target_os = "android", target_arch = "wasm32"));

pub(crate) struct State {
    model: Onboarding,
    dialog: DialogState,
    // A linked product screen is interactive on its own. Keep setup's
    // visit while the person uses that screen and resumes explicitly.
    paused: bool,
}

impl State {
    pub(crate) fn new(cx: &mut Context<'_, Shell>) -> Self {
        Self {
            model: Onboarding::new(),
            dialog: DialogState::new(cx),
            paused: false,
        }
    }

    fn open(&self) -> Option<Open> {
        match self.model.phase() {
            Phase::Open(open) if !self.paused => Some(*open),
            Phase::Open(_) | Phase::Deciding | Phase::Hidden(_) => None,
        }
    }

    fn owns(&self, visit: Visit) -> bool {
        self.open().is_some_and(|open| open.visit == visit)
    }
}

fn client(window: &Window) -> Client {
    if draft::compact(window) {
        Client::Phone
    } else {
        Client::Desktop
    }
}

impl Shell {
    /// Feed the model the same project listing Settings already uses. A
    /// disconnected or unhydrated host cannot prove its project list empty.
    pub(crate) fn settle_onboarding(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        if !DESKTOP || !matches!(self.areas.onboarding.model.phase(), Phase::Deciding) {
            return;
        }
        let facts = self.onboarding_machines();
        let state = &mut self.areas.onboarding;
        if matches!(self.prefs.kept, Kept::File { .. }) {
            let completion = self.prefs.setup.map_or(Completion::Pending, |record| {
                Completion::Completed(record.completed_at)
            });
            state.model.note_completion(completion);
        } else {
            state.model.note_file_unreadable();
        }
        state.model.note_client(client(window));
        if let Some(facts) = facts {
            state.model.note_machines(facts);
        }
        if state.open().is_some() {
            state.dialog.focus(window, cx);
        }
    }

    fn onboarding_machines(&self) -> Option<MachineFacts> {
        if !self.loaded {
            return None;
        }
        let machines = &self.fleet.machines;
        let Some(machine) = machines
            .iter()
            .find(|machine| self.on_this_computer(machine.node))
            .or_else(|| machines.first())
        else {
            return Some(MachineFacts::None);
        };
        let projects = (machine.reach == Reach::Online)
            .then(|| self.areas.workspace.projects.get(&machine.name)?.list())
            .flatten();
        Some(projects.map_or(MachineFacts::ProjectsUnknown, |list| {
            MachineFacts::Projects(if list.projects.is_empty() {
                Projects::None
            } else {
                Projects::Some
            })
        }))
    }

    fn reopen_onboarding(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        if !DESKTOP || self.fleet.machines.is_empty() {
            return;
        }
        let state = &mut self.areas.onboarding;
        state.paused = false;
        state.model.reopen(client(window));
        state.dialog.focus(window, cx);
        cx.notify();
    }

    fn advance_onboarding(
        &mut self,
        visit: Visit,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if !self.areas.onboarding.owns(visit) {
            return;
        }
        match self
            .areas
            .onboarding
            .model
            .next(visit, CompletedAt::at(Utc::now()))
        {
            Advance::Finished(record) => self.keep_onboarding(record, window, cx),
            Advance::Moved => cx.notify(),
            Advance::Ignored => {}
        }
    }

    fn close_onboarding(&mut self, visit: Visit, window: &mut Window, cx: &mut Context<'_, Self>) {
        let state = &mut self.areas.onboarding;
        if state.owns(visit) {
            let record = state.model.complete(CompletedAt::at(Utc::now()));
            self.keep_onboarding(record, window, cx);
        }
    }

    fn keep_onboarding(
        &mut self,
        record: Remember,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.prefs.setup = Some(SetupRecord {
            completed_at: record.at,
        });
        self.command(Command::SavePrefs(Box::new(self.prefs.clone())));
        self.areas.onboarding.dialog.dismissed(window, cx);
        cx.notify();
    }

    fn open_onboarding_step(
        &mut self,
        open: Open,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if !self.areas.onboarding.owns(open.visit) {
            return;
        }
        let section = match open.step {
            Step::Theme => return,
            Step::Machine => None,
            Step::Agents => Some(Section::Providers),
            Step::Project => Some(Section::Projects),
            Step::Orchestration => Some(Section::Agents),
            Step::Phone => Some(Section::Devices),
        };
        if section.is_some() && self.fleet.machines.is_empty() {
            return;
        }
        let state = &mut self.areas.onboarding;
        state.paused = true;
        state.dialog.dismissed(window, cx);
        if let Some(section) = section {
            self.open_settings(Some(section), window, cx);
        } else {
            self.go(Route::Pair, window, cx);
            self.pairing_opened(cx);
        }
    }
}
