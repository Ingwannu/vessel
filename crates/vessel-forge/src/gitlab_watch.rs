//! Authenticated GitLab reads for one checkout's explicit change-request watch.

mod activity;
mod checks;
mod identity;
#[cfg(test)]
mod tests;

use std::time::Duration;

use reqwest::header::HeaderValue;
use reqwest::{Method, StatusCode, Url};
use serde::de::DeserializeOwned;
use vessel_proto::forge::{Checks, ForgeHost, ForgeKind, PullState, RefusedReason};

use crate::change_watch::{GitLabWatchBinding, WatchSnapshot, WatchTarget};
use crate::http::{Call, Http, Reply, Resource};
use crate::{ForgeError, Priority, Token};

use self::identity::{MergeRequest, Project};

const OBSERVATION_TIMEOUT: Duration = Duration::from_secs(35);
const PAGE_SIZE: usize = 100;
const PAGE_LIMIT: u8 = 5;

/// Read-only sign-in for one operator-configured GitLab host on a node.
#[derive(Debug, Clone)]
pub struct GitLabWatch {
    host: ForgeHost,
    api: Url,
    token: Token,
    http: Http,
}

impl GitLabWatch {
    /// Build the reader for one HTTPS GitLab host and a node-owned PAT.
    ///
    /// # Errors
    /// The configured API origin or HTTP client could not be constructed.
    pub fn with_pat(host: ForgeHost, token: Token) -> Result<Self, ForgeError> {
        let api = Url::parse(&format!("https://{host}/api/v4/"))
            .map_err(|_invalid| invalid("GitLab API origin"))?;
        Self::new(host, api, token)
    }

    fn new(host: ForgeHost, api: Url, token: Token) -> Result<Self, ForgeError> {
        Ok(Self {
            host,
            api,
            token,
            http: Http::new()?,
        })
    }

    /// Does this provider own credentials for this exact checkout host?
    #[must_use]
    pub fn matches_host(&self, host: &ForgeHost) -> bool {
        &self.host == host
    }

    /// Read the MR and activity authorized by the selected checkout.
    ///
    /// # Errors
    /// The MR or its activity was unavailable, its identity or head changed
    /// during the read, or its fork relationship was not verified.
    pub async fn snapshot(
        &self,
        target: &WatchTarget,
        expected: Option<GitLabWatchBinding>,
    ) -> Result<WatchSnapshot, ForgeError> {
        if target.repo().kind != ForgeKind::Gitlab || !self.matches_host(&target.repo().host) {
            return Err(refused());
        }
        tokio::time::timeout(OBSERVATION_TIMEOUT, self.observe(target, expected))
            .await
            .map_err(|_elapsed| ForgeError::Down)?
    }

    async fn observe(
        &self,
        target: &WatchTarget,
        expected: Option<GitLabWatchBinding>,
    ) -> Result<WatchSnapshot, ForgeError> {
        let checkout = self.checkout(target).await?;
        let scope = checkout.scope(target).ok_or_else(refused)?;
        if expected.is_some_and(|binding| !scope.holds(binding)) {
            return Err(refused());
        }
        let project = scope.project().to_string();
        let iid = target.number().to_string();
        let mr_path = ["projects", &project, "merge_requests", &iid];
        let mr: MergeRequest = self.one(&mr_path).await?;
        let head = mr.checked_head(target, &scope)?;
        let binding = mr.binding(&scope);
        if expected.is_some_and(|expected| expected != binding) {
            return Err(refused());
        }
        if mr.state() != PullState::Open {
            if self.checkout(target).await?.scope(target).as_ref() != Some(&scope) {
                return Err(invalid("GitLab checkout changed during observation"));
            }
            let pull = mr.pull(target, head, Checks::unknown(), None);
            return Ok(WatchSnapshot::gitlab(
                target.clone(),
                binding,
                pull,
                crate::Timeline::default(),
                std::collections::HashMap::new(),
            ));
        }

        let activity = self
            .activity(&["projects", &project, "merge_requests", &iid, "discussions"])
            .await?;
        let approval = self
            .approvals(&["projects", &project, "merge_requests", &iid, "approvals"])
            .await?;
        let checks = self.checks(&mr, &scope, &head).await?;

        // A response for an earlier head or a changed fork can arrive after
        // either read. In that case leave the monitor's last baseline intact.
        let current: MergeRequest = self.one(&mr_path).await?;
        if current.checked_head(target, &scope)? != head
            || !current.agrees_with(&mr)
            || self.checkout(target).await?.scope(target).as_ref() != Some(&scope)
        {
            return Err(invalid("GitLab merge request changed during observation"));
        }
        let pull = current.pull(target, head, checks, approval);
        Ok(WatchSnapshot::gitlab(
            target.clone(),
            binding,
            pull,
            activity.timeline,
            activity.changes,
        ))
    }

    async fn checkout(&self, target: &WatchTarget) -> Result<Project, ForgeError> {
        self.one(&["projects", target.repo().path.as_str()]).await
    }

    async fn one<T: DeserializeOwned>(&self, path: &[&str]) -> Result<T, ForgeError> {
        let (data, _) = self.get(path, None).await?;
        Ok(data)
    }

    async fn all<T: DeserializeOwned>(&self, path: &[&str]) -> Result<Vec<T>, ForgeError> {
        let mut rows = Vec::new();
        for page in 1..=PAGE_LIMIT {
            let (items, next): (Vec<T>, _) = self.get(path, Some(page)).await?;
            if items.len() > PAGE_SIZE {
                return Err(invalid("GitLab page length"));
            }
            let more = more_pages(page, items.len(), next.as_ref())?;
            rows.extend(items);
            if !more {
                return Ok(rows);
            }
        }
        Err(invalid("GitLab result exceeds the observation bound"))
    }

    async fn get<T: DeserializeOwned>(
        &self,
        path: &[&str],
        page: Option<u8>,
    ) -> Result<(T, Option<HeaderValue>), ForgeError> {
        let mut url = self.api.clone();
        let _ = url
            .path_segments_mut()
            .map_err(|()| invalid("GitLab API origin"))?
            .pop_if_empty()
            .extend(path.iter().copied());
        if let Some(page) = page {
            let _ = url
                .query_pairs_mut()
                .append_pair("per_page", &PAGE_SIZE.to_string())
                .append_pair("page", &page.to_string());
        }
        let (answer, next) = self
            .http
            .send_gitlab(Call {
                method: Method::GET,
                url,
                host: &self.host,
                token: &self.token,
                resource: Resource::Core,
                priority: Priority::Background,
                conditional: false,
                json: None,
            })
            .await?;
        match answer {
            Reply::Body { status, body } if status.is_success() => serde_json::from_slice(&body)
                .map(|value| (value, next))
                .map_err(|_invalid| invalid("GitLab API response")),
            Reply::Body {
                status: StatusCode::NOT_FOUND,
                ..
            } => Err(ForgeError::NotFound),
            Reply::Body { .. } | Reply::NotModified => Err(invalid("GitLab API status")),
        }
    }
}

fn more_pages(page: u8, count: usize, next: Option<&HeaderValue>) -> Result<bool, ForgeError> {
    let Some(next) = next else {
        // GitLab can omit pagination headers on GitLab.com. A full page
        // alone cannot establish completeness, so ask for the next exact page.
        return Ok(count == PAGE_SIZE);
    };
    let next = next
        .to_str()
        .map_err(|_invalid| invalid("GitLab next page"))?
        .trim();
    if next.is_empty() {
        return Ok(false);
    }
    if next.bytes().all(|byte| byte.is_ascii_digit())
        && next.parse::<u8>().ok() == page.checked_add(1)
    {
        return Ok(true);
    }
    Err(invalid("GitLab next page"))
}

const fn invalid(what: &'static str) -> ForgeError {
    ForgeError::Unexpected { what }
}

const fn refused() -> ForgeError {
    ForgeError::Refused {
        reason: RefusedReason::Forbidden,
    }
}

const fn unavailable_details(error: &ForgeError) -> bool {
    matches!(
        error,
        ForgeError::NotFound
            | ForgeError::Refused {
                reason: RefusedReason::Forbidden
            }
    )
}
