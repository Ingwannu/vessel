//! Bind a pasted change-request URL to an already authorized repository.
//! The provider owns the API origin and must verify any fork relationship.

use std::collections::HashMap;
use std::num::NonZeroU64;

use serde::{Deserialize, Serialize};

use vessel_proto::forge::{
    ForgeItemId, ForgeKind, ForgeUrl, PullNumber, PullRequest, PullState, RepoPath, RepoRef,
};

use super::ApprovalChange;
use crate::{Forge, ForgeError, Priority, Timeline};

/// A change request URL and the checkout that granted access to it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct WatchTarget {
    repo: RepoRef,
    project: RepoPath,
    number: PullNumber,
    url: ForgeUrl,
}

impl WatchTarget {
    /// Interpret the path without following the link. GitLab additionally
    /// verifies the selected checkout against the target project before reading.
    #[must_use]
    pub fn resolve(repo: &RepoRef, url: &ForgeUrl) -> Option<Self> {
        let address = url.as_str().strip_prefix("https://")?;
        let (authority, path) = address.split(['?', '#']).next()?.split_once('/')?;
        if !authority.eq_ignore_ascii_case(repo.host.as_str()) {
            return None;
        }
        let path = path.strip_suffix('/').unwrap_or(path);
        let (project, number, route) = match repo.kind {
            ForgeKind::Github => {
                let (slug, number) = path.rsplit_once("/pull/")?;
                if slug.split('/').count() != 2 || !repo.path.as_str().eq_ignore_ascii_case(slug) {
                    return None;
                }
                (slug.to_ascii_lowercase(), number, "pull")
            }
            ForgeKind::Gitlab => {
                let (project, number) = path.rsplit_once("/-/merge_requests/")?;
                (project.to_owned(), number, "-/merge_requests")
            }
            ForgeKind::Unknown => return None,
        };
        if !number.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        let number = PullNumber::new(number.parse().ok()?).ok()?;
        // GitHub's GraphQL pull request argument is an Int.
        if repo.kind == ForgeKind::Github && i32::try_from(number.get()).is_err() {
            return None;
        }
        let project: RepoPath = project.parse().ok()?;
        let url = format!("https://{}/{project}/{route}/{number}", repo.host)
            .parse()
            .ok()?;
        Some(Self {
            repo: repo.clone(),
            project,
            number,
            url,
        })
    }

    pub(crate) const fn project(&self) -> &RepoPath {
        &self.project
    }

    pub(crate) const fn number(&self) -> PullNumber {
        self.number
    }

    /// The canonical address used to identify the observation.
    #[must_use]
    pub const fn url(&self) -> &ForgeUrl {
        &self.url
    }

    /// The repository already authorized by the node.
    #[must_use]
    pub const fn repo(&self) -> &RepoRef {
        &self.repo
    }

    /// Read the target through the caller's authenticated provider and
    /// existing background rate budget. A terminal PR needs no timeline.
    ///
    /// # Errors
    /// The provider could not read the PR or its timeline, or the provider's
    /// identity or returned PR does not match the bound target.
    pub async fn snapshot(&self, forge: &dyn Forge) -> Result<WatchSnapshot, ForgeError> {
        if forge.kind() != self.repo.kind {
            return Err(ForgeError::Unexpected {
                what: "the change request provider",
            });
        }
        let read = forge
            .read(&self.repo, self.number, Priority::Background)
            .await?;
        let summary = &read.pull.summary;
        if summary.repo != self.repo
            || summary.number != self.number
            || Self::resolve(&self.repo, &summary.url).as_ref() != Some(self)
        {
            return Err(ForgeError::Unexpected {
                what: "the watched change request's identity",
            });
        }
        let timeline = if summary.state == PullState::Open {
            forge
                .timeline(&self.repo, self.number, Priority::Background)
                .await?
        } else {
            Timeline::default()
        };
        Ok(WatchSnapshot {
            target: self.clone(),
            pull: read.pull,
            timeline,
            approval_changes: HashMap::new(),
            binding: None,
        })
    }
}

/// The immutable GitLab identities that must survive a monitor's restart.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitLabWatchBinding {
    pub(crate) checkout: NonZeroU64,
    pub(crate) project: NonZeroU64,
    pub(crate) merge_request: NonZeroU64,
}

/// Read data for the initial tool answer and the monitor's observations.
#[derive(Debug)]
pub struct WatchSnapshot {
    pub(super) target: WatchTarget,
    pub(super) pull: PullRequest,
    pub(super) timeline: Timeline,
    pub(super) binding: Option<GitLabWatchBinding>,
    pub(super) approval_changes: HashMap<ForgeItemId, ApprovalChange>,
}

impl WatchSnapshot {
    pub(crate) fn gitlab(
        target: WatchTarget,
        binding: GitLabWatchBinding,
        pull: PullRequest,
        timeline: Timeline,
        approval_changes: HashMap<ForgeItemId, ApprovalChange>,
    ) -> Self {
        Self {
            target,
            pull,
            timeline,
            approval_changes,
            binding: Some(binding),
        }
    }

    /// The verified provider identity that future GitLab reads must match.
    #[must_use]
    pub const fn binding(&self) -> Option<GitLabWatchBinding> {
        self.binding
    }

    /// The initial answer's head, state, checks and review decision.
    #[must_use]
    pub const fn pull(&self) -> &PullRequest {
        &self.pull
    }

    /// Whether the bounded provider reads can seed or advance an open watch.
    /// A truncated page could omit old activity or checks.
    #[must_use]
    pub const fn is_complete(&self) -> bool {
        !self.pull.checks.truncated && !self.timeline.truncated
    }
}
