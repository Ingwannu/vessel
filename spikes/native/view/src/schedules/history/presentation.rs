//! Cached history words and typed links, prepared outside painting.
use super::{
    Outcome, outcome,
    reader::{Reader, SessionLink, Visit},
};
use crate::schedules::{page::Body, presentation::Notice};
use crate::{
    badge::Variant,
    localization::{Date, FormatError, Number, Translator},
};
use std::sync::Arc;
use vessel_proto::automation::{RunErrorCode, RunNumber, RunOutcome, ScheduleRun, SkipReason};

mod detail;
pub use detail::{Inspection, RunDetail};

/// One read-only run row; timestamps use an explicit UTC zone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    /// Accessible name of the action that inspects this exact run.
    pub inspect_label: Arc<str>,
    /// Stable node-authored number, never a list index.
    pub number: RunNumber,
    /// Whole number/time heading, already formatted.
    pub heading: Arc<str>,
    /// Accepted outcome words from the existing table.
    pub outcome: Arc<str>,
    /// Shared badge semantics, selected here rather than by App.
    pub variant: Variant,
    /// Localized typed reason; original private diagnostic stays in Reader.
    pub reason: Option<Arc<str>>,
    /// Original physical destination; absent when no session was created.
    pub link: Option<SessionLink>,
    /// Visible identifier for use in session lookup.
    pub session_label: Option<Arc<str>>,
}
/// A comparable display cache; no field/transport work runs during rendering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// Captured close/refresh/row callbacks retain this history visit.
    pub visit: Visit,
    /// Whole localized dialog heading.
    pub title: Arc<str>,
    /// Distinct loading/empty/failed/content surface.
    pub body: Body,
    /// Confirmed run rows, including read-only history after retirement.
    pub runs: Vec<Run>,
    /// Selected run details or a notice that the bounded list omitted it.
    pub inspection: Option<Inspection>,
    /// One failure explanation, never a second failure badge for that fact.
    pub notice: Option<Notice>,
}
/// Format only a currently open history; full typed formatting errors survive.
/// # Errors
/// Retains catalog failures for the existing localized fallback.
pub fn prepare(reader: &Reader, catalog: &Translator) -> Result<Option<Page>, FormatError> {
    let (Some(visit), Some(body), Some(title)) = (reader.visit(), reader.body(), reader.title())
    else {
        return Ok(None);
    };
    let title = catalog.schedules().history_title(title)?;
    let runs = reader
        .runs()
        .iter()
        .map(|run| prepared_run(reader, visit, run, catalog))
        .collect::<Result<Vec<_>, _>>()?;
    let inspection = if matches!(body, Body::Content | Body::Empty) {
        reader
            .inspected_number()
            .map(|number| detail::prepare(number, reader.runs(), catalog))
            .transpose()?
    } else {
        None
    };
    let notice = reader
        .failure()
        .or(reader.local_failure.as_ref())
        .map(|failure| Notice {
            label: if *failure == crate::schedules::load::Failure::ConnectionChanged {
                catalog.sessions().navigation_original_unavailable().into()
            } else {
                crate::schedules::locale::failure(failure, catalog).into()
            },
            variant: failure.variant(),
        });
    Ok(Some(Page {
        visit,
        title: title.into(),
        body,
        runs,
        inspection,
        notice,
    }))
}
fn prepared_run(
    reader: &Reader,
    visit: Visit,
    run: &ScheduleRun,
    catalog: &Translator,
) -> Result<Run, FormatError> {
    let state = outcome(&run.outcome);
    let words = catalog.schedules();
    let number = Number::count(run.number.get());
    let heading = words.history_run_at(&utc(run.at), number)?;
    let link = reader.session_link(visit, run.number);
    let session_label = super::session(&run.outcome)
        .map(|session| words.history_session(&session.to_string()).map(Into::into))
        .transpose()?;
    Ok(Run {
        number: run.number,
        inspect_label: words
            .history_inspect_run(Number::count(run.number.get()))?
            .into(),
        heading: heading.into(),
        outcome: label(state, catalog).into(),
        variant: badge(state),
        reason: reason(&run.outcome, catalog)?.map(Into::into),
        link,
        session_label,
    })
}
fn utc(at: chrono::DateTime<chrono::Utc>) -> Date {
    Date::DateTime {
        date: at.date_naive(),
        time: at.time(),
        zone: "UTC".to_owned(),
    }
}
fn label(state: Outcome, catalog: &Translator) -> &str {
    let words = catalog.schedules();
    match state {
        Outcome::Making => words.history_making(),
        Outcome::Running => words.history_running(),
        Outcome::Waiting => words.history_waiting(),
        Outcome::Finished => words.history_finished(),
        Outcome::Prompted => words.history_prompted(),
        Outcome::Steered => words.history_steered(),
        Outcome::Queued => words.history_queued(),
        Outcome::Skipped => words.history_skipped(),
        Outcome::Failed => words.history_failed(),
        Outcome::Cancelled => words.history_cancelled(),
        Outcome::Limited => words.history_limited(),
        Outcome::Refused => words.history_refused(),
        Outcome::SessionEnded => words.history_session_ended(),
        Outcome::Interrupted => words.history_interrupted(),
        Outcome::Unknown => words.history_unknown(),
    }
}
fn badge(outcome: Outcome) -> Variant {
    match outcome {
        Outcome::Finished | Outcome::Prompted | Outcome::Steered => Variant::Success,
        Outcome::Failed | Outcome::Refused => Variant::Error,
        Outcome::Waiting | Outcome::Limited => Variant::Warning,
        Outcome::Making
        | Outcome::Running
        | Outcome::Queued
        | Outcome::Skipped
        | Outcome::Cancelled
        | Outcome::SessionEnded
        | Outcome::Interrupted
        | Outcome::Unknown => Variant::Muted,
    }
}
fn reason(outcome: &RunOutcome, catalog: &Translator) -> Result<Option<String>, FormatError> {
    let words = catalog.schedules();
    Ok(match outcome {
        RunOutcome::Skipped { reason } => Some(match reason {
            SkipReason::PreviousRunning => words.history_previous_running().to_owned(),
            SkipReason::PreviousWaiting => words.history_previous_waiting().to_owned(),
            SkipReason::Stopped => words.history_stopped().to_owned(),
            SkipReason::Missed { count } => words.history_missed(Number::count(*count))?,
            SkipReason::Unknown => words.history_reason_unknown().to_owned(),
        }),
        RunOutcome::Failed { error, .. } => Some(error_label(error.code, catalog).to_owned()),
        RunOutcome::Making
        | RunOutcome::Started { .. }
        | RunOutcome::Waiting { .. }
        | RunOutcome::Finished { .. }
        | RunOutcome::Prompted { .. }
        | RunOutcome::Interrupted
        | RunOutcome::Unknown => None,
    })
}
fn error_label(code: RunErrorCode, catalog: &Translator) -> &str {
    let words = catalog.schedules();
    match code {
        RunErrorCode::InvalidRequest => words.history_run_invalid(),
        RunErrorCode::Unauthorized => words.history_run_unauthorized(),
        RunErrorCode::Forbidden => words.history_run_forbidden(),
        RunErrorCode::ProtocolMismatch => words.history_run_protocol(),
        RunErrorCode::NotFound => words.history_run_not_found(),
        RunErrorCode::Conflict => words.history_run_conflict(),
        RunErrorCode::Unsupported => words.history_run_unsupported(),
        RunErrorCode::HarnessNotInstalled => words.history_run_agent_missing(),
        RunErrorCode::SpawnFailed => words.history_run_spawn(),
        RunErrorCode::Unavailable => words.history_run_unavailable(),
        RunErrorCode::Internal => words.history_run_internal(),
        RunErrorCode::Unknown => words.history_reason_unknown(),
    }
}
