//! Clone from GitHub's search (TRACKER 440; `forge.repos`, ADR 0088): the
//! page asks its machine after the field's pause, as the folders are
//! asked, and keeps the answer with the machine and the text it answers
//! (split from `add_flow.rs` for the file budget).
//!
//! [Decision Log]
//! - Purpose: Paseo's GitHub page lists the account's repositories (an
//!   empty field) and a search's (typed text), 30 at a time.
//! - Choice: one answer kept, counted only while its machine and text are
//!   the page's (the page's `repositories.ts`); a failed call keeps no
//!   rows and says Paseo's generic words, never the node's error text.

use vessel_app_link::workspace::{ProjectAsk, ProjectFlowTicket};
use vessel_app_view::workspace::add_flow::model::PageId;
use vessel_app_view::workspace::add_flow::repositories::{REPOSITORY_ROWS, Searched, searched};
use vessel_app_view::workspace::problem::Problem;
use vessel_proto::forge::{RepoLimit, RepoQuery, RepositoryList, SearchRepositories};

use super::Open;
use crate::shell::Shell;

/// One `forge.repos` answer and what it was asked for.
#[derive(Debug, Clone)]
pub(super) struct Repositories {
    machine: String,
    query: String,
    /// The list; `None` when the call failed.
    found: Option<RepositoryList>,
}

/// The machine and query the page searches with, when it searches: the
/// GitHub page, a machine that has `forge.repos`, a field that can be a
/// query.
fn asks(open: &Open) -> Option<(&str, RepoQuery)> {
    let page = open.flow.page();
    if page.kind.id() != PageId::GithubSearch || open.host.is_none() {
        return None;
    }
    let machine = open
        .flow
        .machine()
        .filter(|machine| machine.can_clone && machine.can_search_github)?;
    let query = page.field.parse().ok()?;
    Some((&machine.name, query))
}

/// What the page's search shows for the field as it is now: the answer
/// for this machine and text, else loading while it searches.
pub(super) fn shown(open: &Open) -> Searched {
    let Some((machine, query)) = asks(open) else {
        return Searched::default();
    };
    match &open.repositories {
        Some(answer) if answer.machine == machine => {
            let mut found = searched(answer.found.as_ref());
            if answer.query != query.as_str() {
                found.loading = true;
                if found.error.take().is_some() {
                    found.repositories.clear();
                }
            }
            found
        }
        Some(_) | None => Searched {
            loading: true,
            ..Searched::default()
        },
    }
}

pub(super) fn request(open: &Open, ticket: ProjectFlowTicket) -> Option<ProjectAsk> {
    let (_, query) = asks(open)?;
    let limit = RepoLimit::new(REPOSITORY_ROWS).ok()?;
    Some(ProjectAsk::SearchRepositories(
        SearchRepositories { query, limit },
        ticket,
    ))
}

impl Shell {
    /// Repositories arrived for `query` on `machine`.
    pub(in crate::areas::workspace) fn add_flow_repositories(
        &mut self,
        machine: &str,
        query: &str,
        ticket: ProjectFlowTicket,
        result: Result<RepositoryList, Problem>,
    ) {
        if !self.add_flow_search_is_current(machine, ticket) {
            return;
        }
        let Some(open) = &mut self.areas.workspace.add_flow.open else {
            return;
        };
        // Asks answer in the order they finish: an older text's late
        // answer must not take the place of the current one's.
        if asks(open).is_none_or(|(asked, current)| asked != machine || current.as_str() != query) {
            return;
        }
        open.search = None;
        open.repositories = Some(Repositories {
            machine: machine.to_owned(),
            query: query.to_owned(),
            found: result.ok(),
        });
    }
}
