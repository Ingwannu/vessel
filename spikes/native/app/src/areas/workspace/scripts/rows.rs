//! Join configured names with the node's retained runs. A live run
//! continues to count when its configuration is removed.

use std::collections::BTreeMap;

use vessel_app_kit::Tokens;
use vessel_app_kit::ui::{Context, Div, FluentBuilder as _, ParentElement as _, div};
use vessel_app_link::workspace::ScriptAction;
use vessel_proto::scripts::{ScriptKind, ScriptList, ScriptName};
use vessel_proto::terminals::{TerminalInfo, TerminalKind};
use vessel_proto::workspace::ProjectCommands;

use super::super::widgets::{Tone, badge, row, rows};
use super::actions::{self, Source};
use crate::shell::Shell;

struct Row<'a> {
    kind: ScriptKind,
    run: Option<&'a TerminalInfo>,
    configured: bool,
}

fn entries(list: &ScriptList) -> BTreeMap<&ScriptName, Row<'_>> {
    let mut entries = BTreeMap::new();
    if let ProjectCommands::Listed { scripts, .. } = &list.commands {
        entries.extend(scripts.iter().map(|entry| {
            (
                &entry.name,
                Row {
                    kind: entry.kind(),
                    run: None,
                    configured: true,
                },
            )
        }));
    }
    for run in &list.runs {
        let (name, kind) = match &run.kind {
            TerminalKind::Script { script, .. } => (script, ScriptKind::Script),
            TerminalKind::Service { script, .. } => (script, ScriptKind::Service),
            TerminalKind::Shell { .. } | TerminalKind::Unknown => continue,
        };
        let status = if run.status.is_live() {
            entries.entry(name).or_insert(Row {
                kind,
                run: None,
                configured: false,
            })
        } else if let Some(configured) = entries.get_mut(name) {
            configured
        } else {
            continue;
        };
        if status
            .run
            .is_none_or(|other| run_order(run) > run_order(other))
        {
            status.run = Some(run);
        }
    }
    entries
}

// A still-running service defines the current status even if older launches
// were retained or the configured kind changed.
fn run_order(run: &TerminalInfo) -> impl Ord {
    (run.status.is_live(), run.created_at, run.id)
}

pub(super) fn render(
    shell: &Shell,
    list: &ScriptList,
    controls: Option<&Source>,
    tokens: &Tokens,
    cx: &mut Context<'_, Shell>,
) -> Div {
    let words = shell.words().labels();
    let status = shell.t.lang.conversation();
    let entries = entries(list);
    let approved = matches!(
        &list.commands,
        ProjectCommands::Listed { approved: true, .. }
    );
    let message = match &list.commands {
        ProjectCommands::Invalid { .. } => Some(words.commands_unreadable),
        ProjectCommands::Listed {
            approved: false, ..
        } if !entries.is_empty() => Some(words.not_approved),
        ProjectCommands::None | ProjectCommands::Listed { .. } if entries.is_empty() => {
            Some(words.scripts_empty)
        }
        ProjectCommands::None | ProjectCommands::Listed { .. } => None,
    };
    div().children(message).when(!entries.is_empty(), |body| {
        body.child(
            rows(tokens).children(entries.into_iter().map(|(name, entry)| {
                let kind = match entry.kind {
                    ScriptKind::Script => words.script_kind,
                    ScriptKind::Service => words.service_kind,
                };
                let state = entry.run.map_or_else(
                    || words.script_idle.to_owned(),
                    |run| status.status_word(&run.status),
                );
                let mut status = div().child(badge(kind, Tone::Plain, tokens)).child(badge(
                    state,
                    Tone::Plain,
                    tokens,
                ));
                if let Some(source) = controls {
                    let (primary, secondary) = row_actions(name, &entry, approved);
                    status =
                        status.children(primary.into_iter().chain(secondary).filter_map(
                            |action| actions::button(shell, source, action, tokens, cx),
                        ));
                }
                row(name.to_string(), &[], Some(status), tokens)
            })),
        )
    })
}

fn row_actions(
    name: &ScriptName,
    row: &Row<'_>,
    approved: bool,
) -> (Option<ScriptAction>, Option<ScriptAction>) {
    let can_launch = approved && row.configured;
    if let Some(run) = row.run.filter(|run| run.status.is_live()) {
        let restart = can_launch.then_some(ScriptAction::Restart(run.id));
        (restart, Some(ScriptAction::Stop(run.id)))
    } else {
        (can_launch.then(|| ScriptAction::Run(name.clone())), None)
    }
}

#[cfg(test)]
mod tests;
