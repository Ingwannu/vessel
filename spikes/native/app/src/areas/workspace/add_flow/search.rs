//! The active Add Project query. The timer belongs to the displayed page,
//! and only the latest request can settle it, even if the query repeats.

use vessel_app_kit::ui::Context;
use vessel_app_link::workspace::{ProjectAsk, ProjectFlowTicket};
use vessel_app_view::workspace::add_flow::rows::searches_directories;
use vessel_app_view::workspace::host_folders::{FOLDERS, PAUSE, offered};
use vessel_app_view::workspace::problem::Problem;
use vessel_proto::workspace::host_folders::{FolderSuggestions, SuggestFolders};
use vessel_proto::workspace::suggestions::{SuggestionLimit, SuggestionQuery};

use super::{Folders, Open, repositories};
use crate::shell::Shell;

pub(super) fn folder_query(shell: &Shell, open: &Open) -> Option<SuggestionQuery> {
    let page = open.flow.page();
    let machine = page.kind.machine()?;
    if !searches_directories(page.kind.id())
        || !offered(shell.protocol_of(machine))
        || (open.tabbed && page.field.trim().is_empty())
    {
        return None;
    }
    SuggestionQuery::try_from(page.field.clone()).ok()
}

impl Shell {
    pub(super) fn add_flow_typed(&mut self, text: String, cx: &mut Context<'_, Self>) {
        let Some(open) = &mut self.areas.workspace.add_flow.open else {
            return;
        };
        if open.flow.page().field == text || open.flow.page().submitting {
            return;
        }
        open.flow.set_field(text);
        open.search = None;
        open.debounce = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PAUSE).await;
            let _gone = this.update(cx, |shell, cx| {
                shell.add_flow_search();
                cx.notify();
            });
        }));
        cx.notify();
    }

    pub(super) fn add_flow_search(&mut self) {
        let sheet = &self.areas.workspace.add_flow;
        let Some(open) = &sheet.open else {
            return;
        };
        if open.host.is_none() {
            return;
        }
        let ticket = sheet.requests.next();
        let ask = if let Some(query) = folder_query(self, open) {
            ProjectAsk::SuggestFolders(
                SuggestFolders {
                    query,
                    limit: SuggestionLimit::try_from(FOLDERS).ok(),
                },
                ticket,
            )
        } else if let Some(ask) = repositories::request(open, ticket) {
            ask
        } else {
            return;
        };
        let sheet = &mut self.areas.workspace.add_flow;
        sheet.requests = ticket;
        if let Some(open) = &mut sheet.open {
            open.search = Some(ticket);
        }
        self.add_flow_ask(ask);
    }

    /// Admit the request at the sheet, in addition to the wire's correlation.
    pub(super) fn add_flow_search_is_current(
        &self,
        machine: &str,
        ticket: ProjectFlowTicket,
    ) -> bool {
        self.areas
            .workspace
            .add_flow
            .open
            .as_ref()
            .is_some_and(|open| {
                open.search == Some(ticket)
                    && open.flow.page().kind.machine() == Some(machine)
                    && open.host == self.add_flow_host()
            })
    }

    /// Folders arrived for `query` on `machine`.
    pub(in crate::areas::workspace) fn add_flow_folders(
        &mut self,
        machine: &str,
        query: &str,
        ticket: ProjectFlowTicket,
        result: Result<FolderSuggestions, Problem>,
    ) {
        if !self.add_flow_search_is_current(machine, ticket) {
            return;
        }
        let Some(open) = &mut self.areas.workspace.add_flow.open else {
            return;
        };
        let page = open.flow.page();
        // A slow answer must never displace the list that Enter can choose.
        if !searches_directories(page.kind.id()) || page.field.trim() != query.trim() {
            return;
        }
        open.search = None;
        let _prior = open.folders.insert(
            page.kind.id(),
            Folders {
                machine: machine.to_owned(),
                query: query.to_owned(),
                found: result.ok().map(|found| {
                    found
                        .folders
                        .into_iter()
                        .map(|folder| (folder.path.display().to_string(), folder.shown))
                        .collect()
                }),
            },
        );
    }
}
