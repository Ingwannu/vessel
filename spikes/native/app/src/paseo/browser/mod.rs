//! A local browser handoff and a read-only document surface for one Paseo workspace.

#[cfg(target_os = "linux")]
mod embedded;
mod html;
mod launch;
mod policy;
mod view;

#[cfg(test)]
mod tests;

use gpui::{AnyView, App, AppContext as _, Context, Subscription, Task, Window};
use url::Url;
use vessel_app_kit::{Reveal, TextField, VirtualList};
use vessel_app_link::paseo::{
    files::{FilesError, Preview, WorkspaceDirectory},
    transport::{PaseoConnection, PaseoGeneration},
};

use super::{PageContext, Selection};
use html::{Document, MAX_HTML_BYTES};
use policy::{Link, Target};

const MAX_HISTORY: usize = 32;

pub(super) fn mount(page: &PageContext, window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| Browser::new(page.clone(), window, cx)).into()
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Workspace {
    id: String,
    directory: WorkspaceDirectory,
}

impl Workspace {
    fn from_selection(selection: &Selection) -> Option<Self> {
        let id = selection.workspace_id.clone()?;
        let directory = WorkspaceDirectory::new(selection.workspace_cwd.clone()?).ok()?;
        Some(Self { id, directory })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Scope {
    workspace: Workspace,
    generation: PaseoGeneration,
}

enum State {
    Empty,
    Loading,
    Ready(Document),
    Failed(String),
}

struct Browser {
    page: PageContext,
    address: TextField,
    path_input: TextField,
    address_status: Option<&'static str>,
    launch_ticket: u64,
    launch_pending: bool,
    shown_scope: Option<Scope>,
    #[cfg(target_os = "linux")]
    embedded: embedded::Embedded,
    source: Option<Scope>,
    proposed_link: Option<Url>,
    target: Option<Target>,
    history: Vec<Target>,
    preview_ticket: u64,
    state: State,
    fragment_missing: bool,
    list: VirtualList,
    _selection: Subscription,
    _connection: Task<()>,
}

impl Browser {
    fn new(page: PageContext, window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        let address = TextField::new(
            "https://example.com",
            |this: &mut Self, text, _window, cx| this.open_address(&text, cx),
            window,
            cx,
        );
        address.set_accessible_label("Browser address", cx);
        let path_input = TextField::new(
            "docs/index.html",
            |this: &mut Self, text, window, cx| this.preview_input(&text, window, cx),
            window,
            cx,
        );
        path_input.set_accessible_label("Workspace HTML path", cx);
        let selection = cx.observe(&page.selection, |this, _, cx| this.discard_stale(cx));
        let mut connection = page.client.connection();
        let connection = cx.spawn(async move |this, cx| {
            while connection.changed().await.is_ok() {
                if this.update(cx, Self::discard_stale).is_err() {
                    break;
                }
            }
        });
        Self {
            page,
            address,
            path_input,
            address_status: None,
            launch_ticket: 0,
            launch_pending: false,
            shown_scope: None,
            #[cfg(target_os = "linux")]
            embedded: embedded::Embedded::default(),
            source: None,
            proposed_link: None,
            target: None,
            history: Vec::new(),
            preview_ticket: 0,
            state: State::Empty,
            fragment_missing: false,
            list: VirtualList::new(false),
            _selection: selection,
            _connection: connection,
        }
    }

    fn scope(&self, cx: &App) -> Option<Scope> {
        let workspace = Workspace::from_selection(self.page.selection.read(cx))?;
        let connection = self.page.client.connection();
        let state = connection.borrow();
        let PaseoConnection::Connected { generation, .. } = &*state else {
            return None;
        };
        Some(Scope {
            workspace,
            generation: *generation,
        })
    }

    fn discard_stale(&mut self, cx: &mut Context<'_, Self>) {
        let scope = self.scope(cx);
        #[cfg(target_os = "linux")]
        self.embedded.retire_if_stale(scope.as_ref());
        if self.source.is_some() && self.source != scope {
            self.source = None;
            self.proposed_link = None;
            self.target = None;
            self.history.clear();
            self.preview_ticket = self.preview_ticket.wrapping_add(1);
            self.state = State::Empty;
            self.fragment_missing = false;
            self.list.reset(0);
        }
        cx.notify();
    }

    fn open_address(&mut self, text: &str, cx: &mut Context<'_, Self>) {
        if self.launch_pending {
            return;
        }
        let Some(address) = policy::web_address(text) else {
            self.address_status =
                Some("Enter a complete HTTP or HTTPS address without credentials.");
            cx.notify();
            return;
        };
        self.launch_address(address, cx);
    }

    fn open_proposed(&mut self, ticket: u64, url: &Url, cx: &mut Context<'_, Self>) {
        if self.current(ticket, cx).is_some() && self.proposed_link.as_ref() == Some(url) {
            self.launch_address(url.clone(), cx);
        }
    }

    fn launch_address(&mut self, address: Url, cx: &mut Context<'_, Self>) {
        if self.launch_pending {
            return;
        }
        self.launch_ticket = self.launch_ticket.wrapping_add(1);
        self.launch_pending = true;
        self.address_status = None;
        launch::open(address, self.launch_ticket, cx);
        cx.notify();
    }

    fn address_opened(
        &mut self,
        ticket: u64,
        result: &launch::Outcome,
        cx: &mut Context<'_, Self>,
    ) {
        if ticket != self.launch_ticket {
            return;
        }
        self.launch_pending = false;
        self.address_status = result.message();
        cx.notify();
    }

    fn preview_input(&mut self, text: &str, window: &mut Window, cx: &mut Context<'_, Self>) {
        let Some(scope) = self
            .scope(cx)
            .filter(|scope| self.shown_scope.as_ref() == Some(scope))
        else {
            return;
        };
        let Some(target) = policy::input_path(text) else {
            self.preview_ticket = self.preview_ticket.wrapping_add(1);
            if self.source.as_ref() != Some(&scope) {
                self.history.clear();
                self.target = None;
            }
            self.source = Some(scope);
            self.proposed_link = None;
            self.state = State::Failed("Enter a workspace-relative .html or .htm path.".to_owned());
            cx.notify();
            return;
        };
        self.navigate(scope, target, window, cx);
    }

    fn navigate(
        &mut self,
        scope: Scope,
        target: Target,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self.source.as_ref() != Some(&scope) {
            self.history.clear();
        } else if let Some(back) = self
            .target
            .as_ref()
            .filter(|back| *back != &target)
            .cloned()
        {
            if self.history.len() == MAX_HISTORY {
                let _old = self.history.remove(0);
            }
            self.history.push(back);
        }
        self.load(scope, target, window, cx);
    }

    fn back(&mut self, ticket: u64, window: &mut Window, cx: &mut Context<'_, Self>) {
        let Some(scope) = self.current(ticket, cx) else {
            return;
        };
        if let Some(target) = self.history.pop() {
            self.load(scope, target, window, cx);
        }
    }

    fn current(&self, ticket: u64, cx: &App) -> Option<Scope> {
        let scope = self.scope(cx)?;
        (self.preview_ticket == ticket && self.source.as_ref() == Some(&scope)).then_some(scope)
    }

    fn follow(
        &mut self,
        ticket: u64,
        link: &Link,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(scope) = self.current(ticket, cx) else {
            return;
        };
        if !matches!(self.state, State::Ready(_)) {
            return;
        }
        match link {
            Link::Workspace(target)
                if self
                    .target
                    .as_ref()
                    .is_some_and(|this| this.path == target.path) =>
            {
                if let Some(back) = self
                    .target
                    .replace(target.clone())
                    .filter(|back| back != target)
                {
                    if self.history.len() == MAX_HISTORY {
                        let _old = self.history.remove(0);
                    }
                    self.history.push(back);
                }
                self.proposed_link = None;
                self.reveal_anchor();
                cx.notify();
            }
            Link::Workspace(target) => self.navigate(scope, target.clone(), window, cx),
            Link::Browser(url) => {
                // The proposal is scoped to this document. Leaving it drops
                // the address without ever sending it to the system browser.
                self.proposed_link = Some(url.clone());
                cx.notify();
            }
        }
    }

    fn load(
        &mut self,
        scope: Scope,
        target: Target,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.preview_ticket = self.preview_ticket.wrapping_add(1);
        let ticket = self.preview_ticket;
        self.source = Some(scope.clone());
        self.proposed_link = None;
        self.path_input.set_text(target.path.as_str(), window, cx);
        self.target = Some(target.clone());
        self.state = State::Loading;
        self.fragment_missing = false;
        self.list.reset(0);
        cx.notify();

        let client = self.page.client.clone();
        let transport = scope.clone();
        let task = self.page.runtime.spawn(async move {
            let preview = transport
                .workspace
                .directory
                .read(&client, transport.generation, &target.path)
                .await;
            match preview {
                Ok(Preview::Text { text, .. }) if text.len() <= MAX_HTML_BYTES => {
                    Ok(html::parse(&text, &target.path))
                }
                Ok(Preview::Text { .. }) => Err("HTML preview is limited to 256 KiB.".to_owned()),
                Ok(Preview::Binary) => Err("This file is not UTF-8 HTML.".to_owned()),
                Err(error) => Err(error.to_string()),
            }
        });
        cx.spawn(async move |this, cx| {
            let result = task
                .await
                .unwrap_or_else(|_stopped| Err(FilesError::Unavailable.to_string()));
            let _gone = this.update(cx, |this, cx| {
                if this.current(ticket, cx).as_ref() != Some(&scope) {
                    return;
                }
                this.install(result, cx);
            });
        })
        .detach();
    }

    fn install(&mut self, result: Result<Document, String>, cx: &mut Context<'_, Self>) {
        match result {
            Ok(document) => {
                self.list.reset(document.blocks.len());
                self.state = State::Ready(document);
                self.reveal_anchor();
            }
            Err(error) => self.state = State::Failed(error),
        }
        cx.notify();
    }

    fn reveal_anchor(&mut self) {
        let (State::Ready(document), Some(target)) = (&self.state, &self.target) else {
            return;
        };
        let row = target.anchor.as_ref().map_or_else(
            || (!document.blocks.is_empty()).then_some(0),
            |id| {
                document
                    .blocks
                    .iter()
                    .position(|block| block.anchor.as_ref() == Some(id))
            },
        );
        self.fragment_missing = target.anchor.is_some() && row.is_none();
        if let Some(row) = row {
            self.list.reveal(row, Reveal::Top);
        }
    }
}
