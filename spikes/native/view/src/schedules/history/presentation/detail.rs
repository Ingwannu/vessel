//! Facts already in the confirmed run record, formatted with the history locale.

use super::utc;
use crate::localization::{FormatError, Number, Translator};
use std::sync::Arc;
use vessel_proto::automation::{RunNumber, RunOutput, RunTrigger, ScheduleRun};

/// Projection of the exact selected run within its current history visit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inspection {
    /// The run still belongs to the confirmed list.
    Run(RunDetail),
    /// A successful refresh no longer contains this number.
    Missing(Arc<str>),
}

/// Detail facts keyed to the same run as the prepared outcome row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunDetail {
    /// Stable run number from the node.
    pub number: RunNumber,
    /// Localized due instant for this run.
    pub due: Arc<str>,
    /// Localized distinction between scheduled, caught-up and manual runs.
    pub trigger: Arc<str>,
    /// Label and checked reply from the selected run, if supplied by its node.
    pub output: Option<(Arc<str>, RunOutput)>,
}

pub(super) fn prepare(
    number: RunNumber,
    runs: &[ScheduleRun],
    catalog: &Translator,
) -> Result<Inspection, FormatError> {
    let words = catalog.schedules();
    let Some(run) = runs.iter().find(|run| run.number == number) else {
        return Ok(Inspection::Missing(
            words
                .history_run_missing(Number::count(number.get()))?
                .into(),
        ));
    };
    let trigger = match &run.trigger {
        RunTrigger::Due => words.history_trigger_due().into(),
        RunTrigger::CaughtUp { missed } => words
            .history_trigger_caught_up(Number::count(*missed))?
            .into(),
        RunTrigger::Asked { .. } => words.history_trigger_manual().into(),
        RunTrigger::Unknown => words.history_trigger_unknown().into(),
    };
    Ok(Inspection::Run(RunDetail {
        number,
        due: words.history_due_at(&utc(run.due_at))?.into(),
        trigger,
        output: run
            .output
            .clone()
            .map(|text| (words.history_output().into(), text)),
    }))
}
