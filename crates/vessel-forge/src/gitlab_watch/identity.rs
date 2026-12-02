//! Numeric project membership is resolved from the checkout. A pasted
//! URL may point to that project or its verified direct parent.

use std::num::NonZeroU64;

use chrono::{DateTime, Utc};
use serde::Deserialize;
use vessel_proto::forge::{
    CheckTally, Checks, ForgeLogin, ForgeUrl, Mergeable, PullNumber, PullRequest, PullState,
    PullSummary, PullTitle, RepoPath, ReviewDecision, Reviews,
};
use vessel_proto::workspace::{BranchName, CommitId};

use super::{ForgeError, invalid, refused};
use crate::change_watch::{GitLabWatchBinding, WatchTarget};

pub(super) type ProjectId = NonZeroU64;

#[derive(Deserialize)]
pub(super) struct Project {
    id: ProjectId,
    path_with_namespace: RepoPath,
    #[serde(rename = "forked_from_project")]
    forked_from: Option<ProjectAddress>,
}

#[derive(Deserialize)]
struct ProjectAddress {
    id: ProjectId,
    path_with_namespace: RepoPath,
}

#[derive(PartialEq, Eq)]
pub(super) struct Scope {
    target: ProjectId,
    checkout: ProjectId,
    source: Option<ProjectId>,
}

impl Project {
    pub(super) fn scope(&self, target: &WatchTarget) -> Option<Scope> {
        if self.path_with_namespace != target.repo().path {
            return None;
        }
        if &self.path_with_namespace == target.project() {
            return Some(Scope {
                target: self.id,
                checkout: self.id,
                source: None,
            });
        }
        let parent = self.forked_from.as_ref()?;
        if &parent.path_with_namespace != target.project() || parent.id == self.id {
            return None;
        }
        Some(Scope {
            target: parent.id,
            checkout: self.id,
            source: Some(self.id),
        })
    }
}

impl Scope {
    pub(super) fn holds(&self, binding: GitLabWatchBinding) -> bool {
        binding.checkout == self.checkout && binding.project == self.target
    }

    pub(super) const fn project(&self) -> ProjectId {
        self.target
    }
}

#[derive(Clone, Deserialize, PartialEq, Eq)]
pub(super) struct Pipeline {
    pub(super) id: NonZeroU64,
    pub(super) project_id: Option<ProjectId>,
    pub(super) sha: Option<CommitId>,
    pub(super) status: String,
}

#[derive(Deserialize)]
struct Head {
    head_sha: Option<CommitId>,
}

#[derive(Deserialize)]
pub(super) struct MergeRequest {
    id: NonZeroU64,
    iid: PullNumber,
    project_id: ProjectId,
    target_project_id: ProjectId,
    source_project_id: Option<ProjectId>,
    sha: Option<CommitId>,
    diff_refs: Option<Head>,
    web_url: ForgeUrl,
    state: String,
    title: String,
    #[serde(default)]
    draft: bool,
    author: Option<Author>,
    source_branch: BranchName,
    target_branch: BranchName,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    merged_at: Option<DateTime<Utc>>,
    closed_at: Option<DateTime<Utc>>,
    head_pipeline: Option<Pipeline>,
}

#[derive(Deserialize)]
pub(super) struct Author {
    pub(super) username: String,
    #[serde(default)]
    pub(super) bot: bool,
}

impl MergeRequest {
    pub(super) fn binding(&self, scope: &Scope) -> GitLabWatchBinding {
        GitLabWatchBinding {
            checkout: scope.checkout,
            project: scope.target,
            merge_request: self.id,
        }
    }

    pub(super) fn checked_head(
        &self,
        target: &WatchTarget,
        scope: &Scope,
    ) -> Result<CommitId, ForgeError> {
        if self.iid != target.number()
            || self.project_id != scope.target
            || self.target_project_id != scope.target
            || scope
                .source
                .is_some_and(|source| self.source_project_id != Some(source))
            || WatchTarget::resolve(target.repo(), &self.web_url).as_ref() != Some(target)
        {
            return Err(refused());
        }
        let diff_head = self
            .diff_refs
            .as_ref()
            .and_then(|diff| diff.head_sha.as_ref());
        if self
            .sha
            .as_ref()
            .zip(diff_head)
            .is_some_and(|(sha, diff)| sha != diff)
        {
            return Err(invalid(
                "GitLab merge request has inconsistent head commits",
            ));
        }
        self.sha
            .as_ref()
            .or(diff_head)
            .cloned()
            .ok_or_else(|| invalid("GitLab merge request head"))
    }

    pub(super) fn agrees_with(&self, previous: &Self) -> bool {
        self.id == previous.id
            && self.source_project_id == previous.source_project_id
            && self.target_project_id == previous.target_project_id
            && self.head_pipeline == previous.head_pipeline
            && self.state() == previous.state()
    }

    pub(super) fn state(&self) -> PullState {
        match self.state.as_str() {
            "opened" | "locked" => PullState::Open,
            "merged" => PullState::Merged,
            "closed" => PullState::Closed,
            _ => PullState::Unknown,
        }
    }

    pub(super) const fn pipeline(&self) -> Option<&Pipeline> {
        self.head_pipeline.as_ref()
    }

    pub(super) fn pipeline_project(
        &self,
        scope: &Scope,
        pipeline: &Pipeline,
    ) -> Result<ProjectId, ForgeError> {
        let project = pipeline
            .project_id
            .ok_or_else(|| invalid("GitLab pipeline project"))?;
        if project == scope.target || self.source_project_id == Some(project) {
            Ok(project)
        } else {
            Err(refused())
        }
    }

    pub(super) fn pull(
        self,
        target: &WatchTarget,
        head: CommitId,
        checks: Checks,
        review: Option<ReviewDecision>,
    ) -> PullRequest {
        let state = self.state();
        let review = review.unwrap_or(ReviewDecision::Unknown);
        let mut repo = target.repo().clone();
        repo.path = target.project().clone();
        PullRequest {
            summary: PullSummary {
                repo,
                number: self.iid,
                url: target.url().clone(),
                title: PullTitle::lossy(&self.title),
                state,
                draft: self.draft,
                head_commit: head,
                checks: checks.state,
                review,
                mergeable: Mergeable::Unknown,
                updated_at: self.updated_at,
                tally: CheckTally::of(&checks),
            },
            author: self
                .author
                .and_then(|author| ForgeLogin::lossy(&author.username)),
            head_branch: self.source_branch,
            base: self.target_branch,
            checks,
            reviews: Reviews {
                approved: review == ReviewDecision::Approved,
                ..Reviews::default()
            },
            created_at: self.created_at,
            merged_at: self.merged_at,
            closed_at: self.closed_at,
            merge_methods: Vec::new(),
            read_at: Utc::now(),
        }
    }
}
