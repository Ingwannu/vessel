//! Current supervised services in the checkout resolved by `script.list`.
//! A terminal identifies the supervisor across child restarts. Its
//! lifecycle and ownership are observations at the time of the read.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use vessel_proto::scripts::{ScriptKind, ScriptList, ScriptName};
use vessel_proto::terminals::{ServiceState, TerminalInfo, TerminalKind};
use vessel_proto::workspace::ProjectCommands;

/// One service row per name, plus ended runs only as history for a
/// currently configured service. The node admits at most one live
/// supervisor for a script name in the checkout.
fn preferred(list: &ScriptList) -> BTreeMap<&ScriptName, Option<&TerminalInfo>> {
    let mut services = BTreeMap::new();
    if let ProjectCommands::Listed { scripts, .. } = &list.commands {
        services.extend(
            scripts
                .iter()
                .filter(|entry| entry.kind() == ScriptKind::Service)
                .map(|entry| (&entry.name, None)),
        );
    }
    for terminal in &list.runs {
        let TerminalKind::Service { script, .. } = &terminal.kind else {
            continue;
        };
        let slot = if terminal.is_live() {
            services.entry(script).or_default()
        } else if let Some(configured) = services.get_mut(script) {
            configured
        } else {
            continue;
        };
        // Slot ownership outranks timestamps. A wall-clock change cannot
        // let retained history conceal a live supervisor.
        if slot.is_none_or(|other| order(terminal) > order(other)) {
            *slot = Some(terminal);
        }
    }
    services
}

fn order(terminal: &TerminalInfo) -> impl Ord {
    (terminal.is_live(), terminal.created_at, terminal.id)
}

fn lifecycle(terminal: &TerminalInfo) -> String {
    match (terminal.is_live(), terminal.service.as_ref()) {
        (true, None) => "service lifecycle pending".to_owned(),
        (true, Some(ServiceState::Unknown)) => "service lifecycle unknown".to_owned(),
        (true, Some(state))
        | (
            false,
            Some(
                state @ (ServiceState::Exited { .. }
                | ServiceState::Failed { .. }
                | ServiceState::Stopped),
            ),
        ) => state.summary(),
        (
            false,
            None
            | Some(
                ServiceState::Starting { .. }
                | ServiceState::Running { .. }
                | ServiceState::BackingOff { .. }
                | ServiceState::Unknown,
            ),
        ) => crate::render::status(&terminal.status),
    }
}

pub(super) fn text(list: &ScriptList) -> String {
    let mut output = format!("{}\n", list.root.display());
    if let ProjectCommands::Invalid { message } = &list.commands {
        let _written = writeln!(output, "service configuration unavailable: {message}");
    }
    let services = preferred(list);
    if services.is_empty() && !matches!(&list.commands, ProjectCommands::Invalid { .. }) {
        output.push_str("No services found.\n");
    }
    for (name, run) in services {
        let state = match run {
            Some(run) if run.is_live() => {
                format!("supervisor {} · {}", run.id, lifecycle(run))
            }
            Some(run) => format!("stopped · last run {} · {}", run.id, lifecycle(run)),
            None => "stopped · no recorded run".to_owned(),
        };
        // The legacy list carries process lifecycle. No health producer
        // contributes to it, including for a running process.
        let _written = writeln!(output, "{name}  {state}  health not observed");
    }
    output
}

#[cfg(test)]
mod tests;
