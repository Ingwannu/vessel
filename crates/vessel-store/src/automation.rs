//! Schedules, their runs, saved prompts and hooks (protocol 11, schema 12,
//! ADRs 0033 and 0034): the node's record of what it does on its own.
//!
//! [Decision Log]
//! - Purpose: a schedule's next due time, its count of runs and its state
//!   must survive a restart (a node that forgot a schedule had run would
//!   run it again; one that forgot its count would pass `max_runs`), and
//!   so must its newest runs, the saved prompts, the hooks, their logs and
//!   the delivery keys seen in the last day.
//! - Choice: workspace's way (schema 9): each schedule, saved prompt and
//!   hook is one row holding its `vessel-proto` type as JSON, written whole
//!   on every change, so a field added to the wire needs no migration. A
//!   run and a delivery are rows of their own under their schedule or hook
//!   (deleted with it), trimmed to the newest [`RUNS_KEPT`] and
//!   [`DELIVERIES_KEPT`] when one is added. A saved prompt's name is unique
//!   within its scope (its project, or `''` for the machine's), which the
//!   database holds too.
//! - The node keeps schedules and hooks in memory and reads them once at
//!   start; runs, deliveries and saved prompts are read when asked for.
//! - Rows that no longer decode are skipped with a warning: a bad row
//!   loses that one record, not the node's start.
//! - Hook secrets are not here: they are files of their own (ADR 0034), so
//!   a copy of the database signs nothing.

pub(crate) mod binding;

use chrono::{DateTime, Utc};
use rusqlite::{Connection, OptionalExtension, params};
use vessel_proto::automation::{
    HookDelivery, HookInfo, RunNumber, RunOutput, SavedPrompt, ScheduleInfo, ScheduleRun,
};
use vessel_proto::{Creator, EventSeq, HookId, ProjectId, SavedPromptId, ScheduleId, SessionId};

use crate::codec::{encode, time_to_sql};
use crate::error::StoreError;

/// Runs kept per schedule.
pub const RUNS_KEPT: u32 = 50;
/// Deliveries kept per hook.
pub const DELIVERIES_KEPT: u32 = 100;

/// The original session and inclusive turn markers for a completed scheduled reply.
/// Retained output may use this span but never depends on the session log remaining.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct RunReplySpan {
    /// The session made for this run.
    pub session: SessionId,
    /// The exact `turn_started` sequence acknowledged for the scheduled prompt.
    pub first: EventSeq,
    /// The successful `turn_ended` sequence.
    pub last: EventSeq,
}

/// A reply recorded on the same retained run as its original session and turn.
#[derive(Debug, Clone)]
pub struct CapturedRunReply {
    /// Original turn markers, also retained when output was withheld.
    pub span: RunReplySpan,
    /// Optional checked text and the principal that owned the run when it began.
    pub output: Option<OwnedRunOutput>,
}

/// Private output metadata. Only the authenticated host service may expose the text.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct OwnedRunOutput {
    /// Original schedule definer, never recomputed after an edit or a session delete.
    pub creator: Creator,
    /// The bounded, checked reply.
    pub text: RunOutput,
}

/// One atomic projection of a retained run and its private output from storage.
#[derive(Debug, serde::Deserialize)]
pub struct RetainedRun {
    /// Ordinary history metadata.
    #[serde(flatten)]
    pub run: ScheduleRun,
    /// Available only from the private store read.
    #[serde(default)]
    pub retained_output: Option<OwnedRunOutput>,
}

/// What the store holds about schedules and hooks, read once at start.
#[derive(Debug, Clone, Default)]
pub struct StoredAutomation {
    /// Every schedule, oldest first.
    pub schedules: Vec<ScheduleInfo>,
    /// Every hook, oldest first.
    pub hooks: Vec<HookInfo>,
    /// The delivery keys each hook saw, newest last.
    pub keys: Vec<(HookId, String, DateTime<Utc>)>,
}

/// A change to that record.
#[derive(Debug)]
pub(crate) enum AutomationWrite {
    BindRun(binding::ScheduleRunBinding),
    AdvanceRunBinding {
        previous: binding::ScheduleRunBinding,
        stage: binding::RunBindingStage,
    },
    FinishRunBinding(binding::ScheduleRunBinding),
    /// Insert or replace a schedule.
    Schedule(Box<ScheduleInfo>),
    /// Delete a schedule and its runs.
    ForgetSchedule(ScheduleId),
    /// Insert or replace a run, then trim the schedule's runs.
    Run {
        schedule: ScheduleId,
        run: Box<ScheduleRun>,
    },
    RunReply {
        schedule: ScheduleId,
        run: Box<ScheduleRun>,
        reply: CapturedRunReply,
    },
    /// Insert or replace a saved prompt.
    Prompt(Box<SavedPrompt>),
    /// Delete a saved prompt.
    ForgetPrompt(SavedPromptId),
    /// Insert or replace a hook.
    Hook(Box<HookInfo>),
    /// Delete a hook, its log and its keys.
    ForgetHook(HookId),
    /// Add a delivery to a hook's log, then trim it.
    Delivery {
        hook: HookId,
        delivery: Box<HookDelivery>,
    },
    /// Remember a delivery key, and forget those seen before `forget_before`.
    Key {
        hook: HookId,
        key: String,
        at: DateTime<Utc>,
        forget_before: DateTime<Utc>,
    },
}

/// A saved prompt's scope: its project, or the machine's own.
fn scope(project: Option<ProjectId>) -> String {
    project
        .map(|project| project.to_string())
        .unwrap_or_default()
}

// The public projection is never persisted as an unguarded wire field.
fn encode_run(run: &ScheduleRun) -> Result<String, StoreError> {
    if run.output.is_none() {
        return encode(run);
    }
    let mut metadata = run.clone();
    metadata.output = None;
    encode(&metadata)
}

/// Run updates from the existing scheduler paths, including later archive
/// disposition, keep a reply span already written for this history row.
fn put_run(
    connection: &Connection,
    schedule: ScheduleId,
    run: &ScheduleRun,
) -> Result<usize, StoreError> {
    let number = run.number.get();
    let written = connection
        .prepare_cached(
            "INSERT INTO schedule_runs (schedule, number, run) VALUES (?1, ?2, ?3)
             ON CONFLICT (schedule, number) DO UPDATE SET run =
                 CASE WHEN json_extract(CASE WHEN json_valid(schedule_runs.run)
                      THEN schedule_runs.run END, '$.reply_span.session')
                      = json_extract(excluded.run, '$.outcome.session')
                 THEN json_patch(excluded.run, json_object(
                    'reply_span', json(json_extract(schedule_runs.run, '$.reply_span')),
                    'retained_output', json(json_extract(schedule_runs.run, '$.retained_output'))))
                 ELSE excluded.run END",
        )?
        .execute(params![schedule.to_string(), number, encode_run(run)?])?;
    let _trimmed = connection
        .prepare_cached("DELETE FROM schedule_runs WHERE schedule = ?1 AND number <= ?2")?
        .execute(params![
            schedule.to_string(),
            number.saturating_sub(RUNS_KEPT)
        ])?;
    Ok(written)
}

// Attach a reply only to its retained run and preserve it on subsequent writes.
fn put_run_reply(
    connection: &Connection,
    schedule: ScheduleId,
    run: &ScheduleRun,
    reply: &CapturedRunReply,
) -> Result<usize, StoreError> {
    let text = reply.output.as_ref().map(encode).transpose()?;
    connection
        .prepare_cached(
            "UPDATE schedule_runs
         SET run = json_patch(?3, json_object(
             'reply_span', json(coalesce(json_extract(run, '$.reply_span'), ?4)),
             'retained_output', json(coalesce(json_extract(run, '$.retained_output'), ?6))))
         WHERE schedule = ?1 AND number = ?2
           AND json_extract(?3, '$.outcome.session') = ?5
           AND CASE WHEN json_valid(run) THEN json_extract(run, '$.outcome.session') END = ?5",
        )?
        .execute(params![
            schedule.to_string(),
            run.number.get(),
            encode_run(run)?,
            encode(&reply.span)?,
            reply.span.session.to_string(),
            text
        ])
        .map_err(StoreError::from)
}

/// Apply one change. Writer side.
pub(crate) fn apply(connection: &Connection, write: &AutomationWrite) -> Result<(), StoreError> {
    let changed = match write {
        AutomationWrite::BindRun(binding) => return binding::reserve(connection, *binding),
        AutomationWrite::AdvanceRunBinding { previous, stage } => {
            return binding::advance(connection, *previous, *stage);
        }
        AutomationWrite::FinishRunBinding(binding) => return binding::finish(connection, *binding),
        AutomationWrite::Schedule(schedule) => connection
            .prepare_cached(
                "INSERT INTO schedules (id, created_at, info) VALUES (?1, ?2, ?3)
                 ON CONFLICT (id) DO UPDATE SET info = excluded.info",
            )?
            .execute(params![
                schedule.id.to_string(),
                time_to_sql(schedule.created_at)?,
                encode(schedule)?
            ])?,
        AutomationWrite::ForgetSchedule(id) => connection
            .prepare_cached("DELETE FROM schedules WHERE id = ?1")?
            .execute([id.to_string()])?,
        AutomationWrite::Run { schedule, run } => put_run(connection, *schedule, run)?,
        AutomationWrite::RunReply {
            schedule,
            run,
            reply,
        } => put_run_reply(connection, *schedule, run, reply)?,
        AutomationWrite::Prompt(prompt) => connection
            .prepare_cached(
                "INSERT INTO saved_prompts (id, scope, name, created_at, info)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT (id) DO UPDATE SET name = excluded.name, info = excluded.info",
            )?
            .execute(params![
                prompt.id.to_string(),
                scope(prompt.project),
                prompt.name.as_str(),
                time_to_sql(prompt.created_at)?,
                encode(prompt)?
            ])?,
        AutomationWrite::ForgetPrompt(id) => connection
            .prepare_cached("DELETE FROM saved_prompts WHERE id = ?1")?
            .execute([id.to_string()])?,
        AutomationWrite::Hook(hook) => connection
            .prepare_cached(
                "INSERT INTO hooks (id, created_at, info) VALUES (?1, ?2, ?3)
                 ON CONFLICT (id) DO UPDATE SET info = excluded.info",
            )?
            .execute(params![
                hook.id.to_string(),
                time_to_sql(hook.created_at)?,
                encode(hook)?
            ])?,
        AutomationWrite::ForgetHook(id) => connection
            .prepare_cached("DELETE FROM hooks WHERE id = ?1")?
            .execute([id.to_string()])?,
        AutomationWrite::Delivery { hook, delivery } => {
            let written = connection
                .prepare_cached(
                    "INSERT INTO hook_deliveries (hook, seq, delivery)
                     VALUES (?1, (SELECT COALESCE(MAX(seq), 0) + 1 FROM hook_deliveries
                                  WHERE hook = ?1), ?2)",
                )?
                .execute(params![hook.to_string(), encode(delivery)?])?;
            let _trimmed = connection
                .prepare_cached(
                    "DELETE FROM hook_deliveries WHERE hook = ?1 AND seq <=
                     (SELECT MAX(seq) FROM hook_deliveries WHERE hook = ?1) - ?2",
                )?
                .execute(params![hook.to_string(), DELIVERIES_KEPT])?;
            written
        }
        AutomationWrite::Key {
            hook,
            key,
            at,
            forget_before,
        } => {
            let _forgotten = connection
                .prepare_cached("DELETE FROM hook_keys WHERE hook = ?1 AND seen_at < ?2")?
                .execute(params![hook.to_string(), time_to_sql(*forget_before)?])?;
            connection
                .prepare_cached(
                    "INSERT OR REPLACE INTO hook_keys (hook, key, seen_at) VALUES (?1, ?2, ?3)",
                )?
                .execute(params![hook.to_string(), key, time_to_sql(*at)?])?
        }
    };
    tracing::trace!(rows = changed, "automation record written");
    Ok(())
}

/// Each row's JSON, decoded; one that does not decode is skipped.
fn decoded<T: serde::de::DeserializeOwned>(
    connection: &Connection,
    sql: &str,
    params: impl rusqlite::Params,
    what: &str,
) -> Result<Vec<T>, StoreError> {
    let mut statement = connection.prepare_cached(sql)?;
    let mut rows = statement.query(params)?;
    let mut found = Vec::new();
    while let Some(row) = rows.next()? {
        let text: String = row.get(0)?;
        match serde_json::from_str(&text) {
            Ok(value) => found.push(value),
            Err(error) => tracing::warn!(%error, what, "a stored record does not decode; skipped"),
        }
    }
    Ok(found)
}

/// Schedules, hooks and keys, oldest first. Reader side.
pub(crate) fn load(connection: &Connection) -> Result<StoredAutomation, StoreError> {
    let schedules = decoded(
        connection,
        "SELECT info FROM schedules ORDER BY created_at, id",
        [],
        "schedule",
    )?;
    let hooks = decoded(
        connection,
        "SELECT info FROM hooks ORDER BY created_at, id",
        [],
        "hook",
    )?;
    let mut keys = Vec::new();
    let mut statement =
        connection.prepare_cached("SELECT hook, key, seen_at FROM hook_keys ORDER BY seen_at")?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        let hook: String = row.get(0)?;
        let key: String = row.get(1)?;
        let seen: i64 = row.get(2)?;
        match hook.parse() {
            Ok(hook) => keys.push((hook, key, crate::codec::time_from_sql(seen))),
            Err(_bad) => tracing::warn!("a stored delivery key's hook does not decode; skipped"),
        }
    }
    Ok(StoredAutomation {
        schedules,
        hooks,
        keys,
    })
}

/// A schedule's runs, newest first. Reader side.
pub(crate) fn runs(
    connection: &Connection,
    schedule: ScheduleId,
) -> Result<Vec<ScheduleRun>, StoreError> {
    decoded(
        connection,
        "SELECT run FROM schedule_runs WHERE schedule = ?1 ORDER BY number DESC LIMIT ?2",
        params![schedule.to_string(), RUNS_KEPT],
        "run",
    )
}

pub(crate) fn runs_with_output(
    connection: &Connection,
    schedule: ScheduleId,
) -> Result<Vec<RetainedRun>, StoreError> {
    decoded(
        connection,
        "SELECT run FROM schedule_runs WHERE schedule = ?1 ORDER BY number DESC LIMIT ?2",
        params![schedule.to_string(), RUNS_KEPT],
        "retained run output",
    )
}

pub(crate) fn run_reply_span(
    connection: &Connection,
    schedule: ScheduleId,
    number: RunNumber,
) -> Result<Option<RunReplySpan>, StoreError> {
    let mut spans = decoded(
        connection,
        "SELECT json_extract(run, '$.reply_span') FROM schedule_runs
         WHERE schedule = ?1 AND number = ?2
           AND CASE WHEN json_valid(run) THEN json_type(run, '$.reply_span') END = 'object'",
        params![schedule.to_string(), number.get()],
        "run reply span",
    )?;
    Ok(spans.pop())
}

/// A hook's deliveries, newest first. Reader side.
pub(crate) fn deliveries(
    connection: &Connection,
    hook: HookId,
) -> Result<Vec<HookDelivery>, StoreError> {
    decoded(
        connection,
        "SELECT delivery FROM hook_deliveries WHERE hook = ?1 ORDER BY seq DESC LIMIT ?2",
        params![hook.to_string(), DELIVERIES_KEPT],
        "delivery",
    )
}

/// Saved prompts by name (of one name, the machine's first): every one,
/// or `project`'s and the machine's.
/// Reader side.
pub(crate) fn prompts(
    connection: &Connection,
    project: Option<ProjectId>,
) -> Result<Vec<SavedPrompt>, StoreError> {
    match project {
        None => decoded(
            connection,
            "SELECT info FROM saved_prompts ORDER BY name, scope, id",
            [],
            "saved prompt",
        ),
        Some(project) => decoded(
            connection,
            "SELECT info FROM saved_prompts WHERE scope IN ('', ?1) ORDER BY name, scope, id",
            [project.to_string()],
            "saved prompt",
        ),
    }
}

/// One saved prompt. Reader side.
pub(crate) fn prompt(
    connection: &Connection,
    id: SavedPromptId,
) -> Result<Option<SavedPrompt>, StoreError> {
    Ok(decoded(
        connection,
        "SELECT info FROM saved_prompts WHERE id = ?1",
        [id.to_string()],
        "saved prompt",
    )?
    .into_iter()
    .next())
}

/// The saved prompt called `name` in `project`'s scope (or the machine's),
/// and how many saved prompts there are. Reader side.
pub(crate) fn named(
    connection: &Connection,
    project: Option<ProjectId>,
    name: &str,
) -> Result<(Option<SavedPromptId>, u64), StoreError> {
    let found: Option<String> = connection
        .prepare_cached("SELECT id FROM saved_prompts WHERE scope = ?1 AND name = ?2")?
        .query_row(params![scope(project), name], |row| row.get(0))
        .optional()?;
    let count: i64 = connection
        .prepare_cached("SELECT COUNT(*) FROM saved_prompts")?
        .query_row([], |row| row.get(0))?;
    Ok((
        found.and_then(|id| id.parse().ok()),
        u64::try_from(count).unwrap_or(0),
    ))
}
