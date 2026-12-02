//! Explicit script controls. The display ticket and selected node fence a
//! queued click. The daemon owns approval and process lifetime.

use vessel_app_kit::ui::{
    Context, Div, ElementId, Stateful, StatefulInteractiveElement as _, Window,
};
use vessel_app_kit::{ButtonKind, ButtonState, Tokens, button_with_kind};
use vessel_app_link::workspace::{
    Ask, ScriptAction, ScriptChange, ScriptChangeReceipt, ScriptRead,
};
use vessel_app_view::layout::{LayoutKey, TabId, Target};
use vessel_app_view::toasts::ToastTone;
use vessel_app_view::workspace::problem::Problem;
use vessel_proto::scripts::ScriptRunOutcome;
use vessel_proto::workspace::ProjectCommands;

use crate::shell::Shell;

#[derive(Clone)]
pub(super) struct Source {
    pub(super) workspace: LayoutKey,
    pub(super) tab: TabId,
    pub(super) read: ScriptRead,
}

pub(super) struct Pending {
    source: Source,
    ask: ScriptChange,
}

pub(super) fn button(
    shell: &Shell,
    source: &Source,
    action: ScriptAction,
    tokens: &Tokens,
    cx: &mut Context<'_, Shell>,
) -> Option<Stateful<Div>> {
    let _node = source.read.node?;
    let state = if shell.areas.workspace.scripts.changing.is_some() {
        ButtonState::Disabled
    } else {
        ButtonState::Enabled
    };
    let words = shell.words().labels();
    let (id, label, kind) = match &action {
        ScriptAction::Run(script) => (
            format!("script-run-{script}"),
            words.script_run,
            ButtonKind::Secondary,
        ),
        ScriptAction::Restart(terminal) => (
            format!("script-restart-{terminal}"),
            words.script_restart,
            ButtonKind::Secondary,
        ),
        ScriptAction::Stop(terminal) => (
            format!("script-stop-{terminal}"),
            words.stop,
            ButtonKind::Destructive,
        ),
    };
    let source = source.clone();
    Some(
        button_with_kind(ElementId::Name(id.into()), label, kind, state, tokens).on_click(
            cx.listener(move |shell, _event, window, cx| {
                shell.change_from_scripts(&source, action.clone(), window, cx);
            }),
        ),
    )
}

impl Shell {
    pub(super) fn change_from_scripts(
        &mut self,
        source: &Source,
        action: ScriptAction,
        window: &Window,
        cx: &mut Context<'_, Self>,
    ) {
        let LayoutKey::Session { machine, .. } = &source.workspace else {
            return;
        };
        let Some(node) = source.read.node else {
            return;
        };
        if !self.layout_panel_visible(&source.workspace, source.tab, window)
            || !self.layout_tab_matches(&source.workspace, source.tab, &Target::Scripts)
            || super::shown_node(self, &source.workspace) != Some(node)
            || !may_apply(self, source, &action)
        {
            return;
        }
        let scripts = &mut self.areas.workspace.scripts;
        scripts.sequence = scripts.sequence.next();
        let ask = ScriptChange {
            id: scripts.sequence,
            node,
            session: source.read.session,
            action,
        };
        scripts.changing = Some(Pending {
            source: source.clone(),
            ask: ask.clone(),
        });
        self.ask(machine.as_str(), Ask::ChangeScript(ask));
        cx.notify();
    }

    pub(in crate::areas::workspace) fn script_changed(
        &mut self,
        machine: &str,
        ask: &ScriptChange,
        result: Result<ScriptChangeReceipt, Problem>,
        cx: &mut Context<'_, Self>,
    ) {
        let scripts = &mut self.areas.workspace.scripts;
        let Some(change) = scripts.changing.take_if(|change| {
            &change.ask == ask
                && matches!(&change.source.workspace, LayoutKey::Session { machine: owner, .. }
                    if owner.as_str() == machine)
        }) else {
            return;
        };
        if let Some(read) = scripts.shown.as_mut().filter(|read| {
            read.source.node == Some(ask.node)
                && read.workspace == change.source.workspace
                && read.tab == change.source.tab
        }) {
            // Even a lost acknowledgement may have reached the terminal. Read
            // the actual state once the previous read settles.
            read.invalidated = true;
        }
        if crate::areas::layout::current_key(self).as_ref() != Ok(&change.source.workspace) {
            return;
        }
        let words = self.words();
        let failure = match result {
            Ok(ScriptChangeReceipt::Stopping) => return,
            Ok(ScriptChangeReceipt::Run(outcome)) => match *outcome {
                ScriptRunOutcome::Started { .. } => return,
                ScriptRunOutcome::NeedsApproval { .. } => words.labels().not_approved.to_owned(),
                ScriptRunOutcome::Refused { .. } => match &ask.action {
                    ScriptAction::Restart(_) => words.labels().script_restart_failed,
                    ScriptAction::Run(_) | ScriptAction::Stop(_) => {
                        words.labels().script_start_failed
                    }
                }
                .to_owned(),
            },
            Err(problem) => words.problem(&problem),
        };
        self.toast(failure, ToastTone::Error, cx);
    }
}

fn may_apply(shell: &Shell, source: &Source, action: &ScriptAction) -> bool {
    if shell.areas.workspace.scripts.changing.is_some() {
        return false;
    }
    let Some(read) = super::shown(shell, &source.workspace, source.tab) else {
        return false;
    };
    if read.source != source.read
        || read.pending
        || super::should_read(shell, &source.workspace, Some(read))
    {
        return false;
    }
    let Some(Ok(list)) = read.result.as_ref() else {
        return false;
    };
    let mut running = list.runs.iter().filter(|run| run.status.is_live());
    let is_approved = |name| {
        matches!(&list.commands, ProjectCommands::Listed { approved: true, scripts, .. }
            if scripts.iter().any(|entry| &entry.name == name))
    };
    match action {
        ScriptAction::Run(script) => {
            is_approved(script) && !running.any(|run| run.kind.script() == Some(script))
        }
        ScriptAction::Restart(terminal) => {
            running.any(|run| run.id == *terminal && run.kind.script().is_some_and(is_approved))
        }
        ScriptAction::Stop(terminal) => {
            running.any(|run| run.id == *terminal && run.kind.script().is_some())
        }
    }
}
