//! Read jobs belonging to the MR's verified current head pipeline.

use std::collections::HashSet;
use std::num::NonZeroU64;

use serde::Deserialize;
use vessel_proto::forge::{CheckName, CheckRun, CheckState, Checks, ChecksState, RunId};
use vessel_proto::workspace::CommitId;

use super::identity::{MergeRequest, Pipeline, Scope};
use super::{ForgeError, GitLabWatch, invalid, unavailable_details};

#[derive(Deserialize)]
struct Job {
    id: NonZeroU64,
    name: String,
    status: String,
    #[serde(default)]
    allow_failure: bool,
}

impl GitLabWatch {
    pub(super) async fn checks(
        &self,
        mr: &MergeRequest,
        scope: &Scope,
        head: &CommitId,
    ) -> Result<Checks, ForgeError> {
        let Some(pipeline) = mr.pipeline() else {
            return Ok(Checks {
                state: ChecksState::None,
                ..Checks::unknown()
            });
        };
        let project = mr.pipeline_project(scope, pipeline)?.to_string();
        let id = pipeline.id.to_string();
        let path = ["projects", &project, "pipelines", &id];
        let state = check_state(&pipeline.status);
        let checked: Pipeline = match self.one(&path).await {
            Ok(checked) => checked,
            Err(error) if unavailable_details(&error) => {
                // The authenticated MR still names this pipeline. Its
                // status can stand on its own if it names the source SHA.
                return Ok(if pipeline.sha.as_ref() == Some(head) {
                    summarize(state, pipeline_failure(&id, state).into_iter().collect())
                } else {
                    Checks::unknown()
                });
            }
            Err(error) => return Err(error),
        };
        if checked.project_id != pipeline.project_id
            || checked.id != pipeline.id
            || checked.status != pipeline.status
            || pipeline
                .sha
                .as_ref()
                .is_some_and(|sha| checked.sha.as_ref() != Some(sha))
        {
            return Err(invalid("GitLab pipeline changed during observation"));
        }
        // A pipeline on a synthetic merge result does not establish checks
        // for this MR source commit. Its discussions remain readable.
        if checked.sha.as_ref() != Some(head) {
            return Ok(Checks::unknown());
        }
        let mut runs = self
            .runs(&["projects", &project, "pipelines", &id, "jobs"])
            .await?;
        if state == CheckState::Failed && runs.iter().all(|run| run.state != CheckState::Failed) {
            let bridges = self
                .runs(&["projects", &project, "pipelines", &id, "bridges"])
                .await?;
            // GitLab job and bridge IDs share the same CI build namespace.
            let job_ids: HashSet<_> = runs.iter().filter_map(|run| run.run).collect();
            runs.extend(
                bridges
                    .into_iter()
                    .filter(|run| run.run.is_some_and(|id| !job_ids.contains(&id))),
            );
            if runs.iter().all(|run| run.state != CheckState::Failed) {
                runs.extend(pipeline_failure(&id, state));
            }
        }
        Ok(summarize(state, runs))
    }

    async fn runs(&self, path: &[&str]) -> Result<Vec<CheckRun>, ForgeError> {
        let jobs: Vec<Job> = match self.all(path).await {
            Ok(jobs) => jobs,
            // The MR can expose the pipeline while detailed jobs are private.
            Err(error) if unavailable_details(&error) => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };
        let mut seen = HashSet::new();
        jobs.into_iter()
            .map(|job| {
                let run = RunId::new(job.id.get())
                    .map_err(|_invalid| invalid("GitLab job identifier"))?;
                if !seen.insert(run) {
                    return Err(invalid("GitLab jobs are repeated"));
                }
                let state = check_state(&job.status);
                let state = if job.allow_failure && state == CheckState::Failed {
                    CheckState::Passed
                } else {
                    state
                };
                Ok(CheckRun {
                    run: Some(run),
                    ..CheckRun::named(CheckName::lossy(&job.name), state, None)
                })
            })
            .collect()
    }
}

fn pipeline_failure(id: &str, state: CheckState) -> Option<CheckRun> {
    (state == CheckState::Failed)
        .then(|| CheckRun::named(CheckName::lossy(&format!("Pipeline {id}")), state, None))
}

fn check_state(status: &str) -> CheckState {
    match status {
        "success" | "passed" => CheckState::Passed,
        "failed" => CheckState::Failed,
        "canceled" | "cancelled" => CheckState::Cancelled,
        "skipped" => CheckState::Skipped,
        "created"
        | "waiting_for_resource"
        | "preparing"
        | "pending"
        | "running"
        | "manual"
        | "scheduled" => CheckState::Pending,
        _ => CheckState::Unknown,
    }
}

fn summarize(pipeline: CheckState, mut runs: Vec<CheckRun>) -> Checks {
    let mut checks = Checks::unknown();
    for run in &runs {
        match run.state {
            CheckState::Passed | CheckState::Skipped => {
                checks.passed = checks.passed.saturating_add(1);
            }
            CheckState::Failed => checks.failed = checks.failed.saturating_add(1),
            CheckState::Pending => checks.pending = checks.pending.saturating_add(1),
            CheckState::Cancelled | CheckState::Unknown => {}
        }
    }
    checks.state = if checks.failed > 0 || pipeline == CheckState::Failed {
        ChecksState::Failing
    } else {
        match pipeline {
            CheckState::Passed => ChecksState::Passing,
            CheckState::Pending => ChecksState::Pending,
            CheckState::Cancelled => ChecksState::Cancelled,
            CheckState::Skipped => ChecksState::None,
            CheckState::Failed | CheckState::Unknown => ChecksState::Unknown,
        }
    };
    checks.failing = runs
        .iter()
        .filter(|run| run.state == CheckState::Failed)
        .take(Checks::MAX_FAILING)
        .cloned()
        .collect();
    checks.truncated = runs.len() > Checks::MAX_RUNS;
    runs.truncate(Checks::MAX_RUNS);
    checks.runs = runs;
    checks
}
