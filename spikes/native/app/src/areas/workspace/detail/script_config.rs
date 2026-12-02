//! Read-only script and service declarations for the selected project.
//! The existing project command reply owns parsing and peer projection.

use vessel_app_kit::Tokens;
use vessel_app_kit::ui::{Div, ParentElement as _};
use vessel_app_view::workspace::problem::Problem;
use vessel_app_view::workspace::words::WorkspaceWords;
use vessel_proto::workspace::ProjectCommands;

use super::super::{approval, widgets};

pub(super) fn section(
    words: &dyn WorkspaceWords,
    commands: Option<&Result<ProjectCommands, Problem>>,
    tokens: &Tokens,
) -> Option<Div> {
    let scripts = match commands {
        Some(Ok(ProjectCommands::Listed { scripts, .. })) => scripts.as_slice(),
        Some(Ok(ProjectCommands::None)) => &[],
        // The Commands section owns the waiting/failure message. Hiding
        // this section on a refusal avoids presenting a false empty list.
        None | Some(Err(_) | Ok(ProjectCommands::Invalid { .. })) => return None,
    };
    let body = if scripts.is_empty() {
        widgets::empty(words.labels().none, tokens)
    } else {
        widgets::rows(tokens).children(scripts.iter().enumerate().map(|(index, script)| {
            let description = approval::script_description(words, script.view(), None, tokens);
            let row = widgets::row(description, &[], None, tokens);
            #[cfg(test)]
            let row = {
                let name = script.name.clone();
                vessel_app_kit::ui::InteractiveElement::debug_selector(row, move || {
                    format!("configured-script-{name}")
                })
            };
            widgets::divided(row, index, tokens)
        }))
    };
    let section = widgets::section(words.labels().scripts_and_services, None, body, tokens);
    #[cfg(test)]
    let section = vessel_app_kit::ui::InteractiveElement::debug_selector(section, || {
        "project-script-config".to_owned()
    });
    Some(section)
}

#[cfg(test)]
mod tests;
