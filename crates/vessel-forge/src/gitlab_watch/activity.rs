//! Read human activity and approval transitions for an already verified MR.

use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Utc};
use serde::Deserialize;
use vessel_proto::forge::{
    ForgeItemId, ForgeLogin, PullBody, ReviewDecision, ReviewState, TimelineItem,
};

use super::identity::Author;
use super::{ForgeError, GitLabWatch, invalid, unavailable_details};
use crate::Timeline;
use crate::change_watch::ApprovalChange;

const MAX_NOTES: usize = 5_000;

pub(super) struct Activity {
    pub(super) timeline: Timeline,
    pub(super) changes: HashMap<ForgeItemId, ApprovalChange>,
}

#[derive(Deserialize)]
struct Discussion {
    notes: Vec<Note>,
}

#[derive(Deserialize)]
struct Note {
    id: std::num::NonZeroU64,
    created_at: DateTime<Utc>,
    #[serde(default)]
    system: bool,
    body: Option<String>,
    author: Option<Author>,
}

#[derive(Deserialize)]
struct Approvals {
    #[serde(rename = "approvals_required")]
    required: Option<u32>,
    #[serde(rename = "approvals_left")]
    left: Option<u32>,
    approved: Option<bool>,
}

impl GitLabWatch {
    pub(super) async fn activity(&self, path: &[&str]) -> Result<Activity, ForgeError> {
        let discussions: Vec<Discussion> = self.all(path).await?;
        let mut seen = HashSet::new();
        let mut timeline = Timeline::default();
        let mut changes = HashMap::new();
        for note in discussions
            .into_iter()
            .flat_map(|discussion| discussion.notes)
        {
            if seen.len() == MAX_NOTES || !seen.insert(note.id) {
                return Err(invalid(
                    "GitLab discussion notes are incomplete or repeated",
                ));
            }
            let id: ForgeItemId = format!("gitlab-note:{}", note.id)
                .parse()
                .map_err(|_invalid| invalid("GitLab discussion note identifier"))?;
            // The watch only needs IDs, times and system actions. Keep text
            // and URLs from human notes out of the resulting digest.
            let body = PullBody::lossy("");
            let author = note
                .author
                .as_ref()
                .and_then(|author| ForgeLogin::lossy(&author.username));
            if note.system {
                let text = note
                    .body
                    .as_deref()
                    .unwrap_or_default()
                    .trim()
                    .to_ascii_lowercase();
                let state = match approval_change(&text) {
                    Some(change) => {
                        let _previous = changes.insert(id.clone(), change);
                        ReviewState::Commented
                    }
                    None if text.starts_with("approved this merge request") => {
                        ReviewState::Approved
                    }
                    None => continue,
                };
                timeline.items.push(TimelineItem::Review {
                    id,
                    author,
                    body,
                    created_at: note.created_at,
                    url: None,
                    state,
                });
            } else if note
                .author
                .is_none_or(|author| !author.bot && !author.username.ends_with("[bot]"))
            {
                timeline.items.push(TimelineItem::Comment {
                    id,
                    author,
                    body,
                    created_at: note.created_at,
                    url: None,
                    review: None,
                    thread: None,
                });
            }
        }
        timeline.items.sort_by(|left, right| {
            (left.created_at(), left.id()).cmp(&(right.created_at(), right.id()))
        });
        Ok(Activity { timeline, changes })
    }

    pub(super) async fn approvals(
        &self,
        path: &[&str],
    ) -> Result<Option<ReviewDecision>, ForgeError> {
        let value: Approvals = match self.one(path).await {
            Ok(value) => value,
            Err(error) if unavailable_details(&error) => return Ok(None),
            Err(error) => return Err(error),
        };
        let decision = match (value.required, value.left) {
            (Some(required), Some(left)) if required > 0 && left <= required => {
                if left == 0 {
                    ReviewDecision::Approved
                } else {
                    ReviewDecision::ReviewRequired
                }
            }
            _ if value.approved == Some(true) => ReviewDecision::Approved,
            _ => ReviewDecision::Unknown,
        };
        Ok(Some(decision))
    }
}

fn approval_change(text: &str) -> Option<ApprovalChange> {
    if text.starts_with("unapproved this merge request")
        || text.starts_with("removed approval")
        || text.starts_with("revoked approval")
    {
        Some(ApprovalChange::Removed)
    } else if text.starts_with("reset approvals") {
        Some(ApprovalChange::Reset)
    } else {
        None
    }
}
