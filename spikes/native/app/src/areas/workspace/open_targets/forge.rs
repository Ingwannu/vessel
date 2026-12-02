//! A verified Forge choice for the editor chooser or the remote-only header.
//! Both discovery and a fresh explicit launch use the original admitted connection.

use std::time::Instant;

use vessel_app_kit::assets::Glyph;
use vessel_app_kit::theme::radius;
use vessel_app_kit::ui::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, div, px,
};
use vessel_app_kit::{Tokens, glyph};
use vessel_app_link::{
    Command, DeliveryGuard,
    workspace::code_source::{Answer, Body, Request},
};
use vessel_app_view::open_targets::{ForgeSite, ForgeTarget, forge_target};
use vessel_app_view::prefs::HeaderChoice;
use vessel_app_view::toasts::ToastTone;
use vessel_app_view::workspace::{
    file_scope::FileScope,
    file_ticket::{FileTicket, FileTickets},
};
use vessel_proto::SessionId;
use vessel_proto::workspace::{
    BranchName, OriginRepo, RelPath, WorkspaceRoot, serves_origin, serves_origin_web_host,
};

use crate::routes::Route;
use crate::shell::Shell;

use super::header::Shown;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::areas::workspace) struct ForgeFile {
    /// Path relative to the checked-out repository.
    pub path: RelPath,
    /// The displayed Files location's optional requested line.
    pub line: Option<u32>,
    /// Exact Files instance, including a same-path reopening.
    pub opening: FileTicket,
}

/// The selected checkout tree or its exact admitted file opening.
pub(in crate::areas::workspace) enum ForgeSelection {
    Tree,
    File(ForgeFile),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Owner {
    scope: FileScope,
    session: SessionId,
    folder: Option<String>,
    alias_web: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Checkout {
    origin: OriginRepo,
    branch: BranchName,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Offer {
    owner: Owner,
    checkout: Checkout,
    file: Option<ForgeFile>,
    target: ForgeTarget,
}

impl Offer {
    pub(super) const fn site(&self) -> ForgeSite {
        self.target.site
    }
}

#[derive(Clone)]
struct Press {
    offered: Offer,
    local: Option<Shown>,
}

struct Read {
    owner: Owner,
    request: Request,
    open: Option<Press>,
}

struct Discovery {
    owner: Owner,
    read_at: Instant,
    checkout: Option<(Checkout, DeliveryGuard)>,
}

#[derive(Default)]
pub(super) struct State {
    tickets: FileTickets,
    reading: Option<Read>,
    discovery: Option<Discovery>,
}

impl Shell {
    fn forge_owner(&self) -> Option<Owner> {
        if self.route != Route::Session {
            return None;
        }
        let session = self.areas.session.open.as_ref()?;
        let machine = self
            .fleet
            .machines
            .iter()
            .find(|known| known.name == session.machine)?;
        if !machine.protocol.is_some_and(serves_origin) {
            return None;
        }
        let connection = machine.connection_context()?;
        if session
            .binding
            .as_ref()
            .is_some_and(|binding| !binding.admits(&connection, session.session))
        {
            return None;
        }
        let card = machine
            .sessions
            .iter()
            .find(|card| card.session == session.session)?;
        let root = if let Some(worktree) = card.detail.worktree {
            WorkspaceRoot::Worktree { worktree }
        } else {
            WorkspaceRoot::Project {
                project: card.detail.project?,
            }
        };
        // This cached card identifies the request. Link verifies the session
        // still owns that typed root before asking for any Git facts.
        Some(Owner {
            session: session.session,
            scope: FileScope::new(connection, root),
            folder: card.detail.cwd.clone(),
            alias_web: machine.protocol.is_some_and(serves_origin_web_host),
        })
    }

    fn desktop_blocks_forge(&self) -> bool {
        self.shown_workspace().is_some_and(|shown| {
            let open = &self.areas.workspace.open;
            open.probe.is_some()
                && open
                    .listed
                    .get(&shown.root)
                    .is_none_or(|listed| !listed.targets.is_empty())
        })
    }

    fn forge_offer(&self, owner: &Owner) -> Option<Offer> {
        let discovery = self.areas.workspace.open.forge.discovery.as_ref()?;
        if &discovery.owner != owner {
            return None;
        }
        let (checkout, guard) = discovery.checkout.as_ref()?;
        guard.validate(owner.scope.connection()).ok()?;
        let file = match self.code_forge_file(&owner.scope)? {
            ForgeSelection::Tree => None,
            ForgeSelection::File(file) => Some(file),
        };
        let target = forge_target(
            &checkout.origin,
            &checkout.branch,
            file.as_ref().map(|file| (&file.path, file.line)),
        )?;
        Some(Offer {
            owner: owner.clone(),
            checkout: checkout.clone(),
            file,
            target,
        })
    }

    pub(super) fn cached_forge_offer(&self) -> Option<Offer> {
        self.forge_offer(&self.forge_owner()?)
    }

    fn forge_press_current(&self, press: &Press) -> bool {
        self.cached_forge_offer().as_ref() == Some(&press.offered)
            && self.forge_press_selected(press)
    }

    fn forge_press_selected(&self, press: &Press) -> bool {
        press.local.as_ref().map_or_else(
            || !self.desktop_blocks_forge(),
            |shown| {
                self.shown_workspace().as_ref() == Some(shown)
                    && self.saved_header_choice(shown)
                        == Some(HeaderChoice::Forge(press.offered.site()))
            },
        )
    }

    pub(super) fn open_header_forge(&mut self, offered: Offer, shown: Option<Shown>) {
        self.read_forge(
            offered.owner.clone(),
            Some(Press {
                offered,
                local: shown,
            }),
        );
    }

    fn read_forge(&mut self, owner: Owner, open: Option<Press>) {
        if self.forge_owner().as_ref() != Some(&owner) {
            return;
        }
        if open
            .as_ref()
            .is_some_and(|press| !self.forge_press_current(press))
        {
            return;
        }
        let state = &mut self.areas.workspace.open.forge;
        if state
            .reading
            .as_ref()
            .is_some_and(|reading| reading.owner == owner)
            || (open.is_none() && state.discovered(&owner))
        {
            return;
        }
        let Ok(ticket) = state.tickets.issue() else {
            return;
        };
        let request = Request::HeaderStatus {
            scope: owner.scope.clone(),
            session: owner.session,
            ticket,
        };
        state.reading = Some(Read {
            owner,
            request: request.clone(),
            open,
        });
        self.command(Command::CodeSource(request));
    }

    pub(crate) fn header_forge_answer(&mut self, answer: Answer, cx: &mut Context<'_, Self>) {
        let state = &mut self.areas.workspace.open.forge;
        if state
            .reading
            .as_ref()
            .is_none_or(|read| &read.request != answer.request())
        {
            return;
        }
        let Some(read) = state.reading.take() else {
            return;
        };
        if self.forge_owner().as_ref() != Some(&read.owner) {
            return;
        }
        let (_, guard, Body::HeaderStatus(result)) = answer.into_parts() else {
            return;
        };
        let checkout = guard
            .filter(|guard| guard.validate(read.owner.scope.connection()).is_ok())
            .zip(result.ok())
            .and_then(|(guard, status)| {
                let mut origin = status.origin?;
                if !read.owner.alias_web {
                    origin.omit_verified_web_host();
                }
                Some((
                    Checkout {
                        origin,
                        branch: status.branch?,
                    },
                    guard,
                ))
            });
        self.areas.workspace.open.forge.discovery = Some(Discovery {
            owner: read.owner.clone(),
            read_at: Instant::now(),
            checkout,
        });
        if let Some(opened) = read.open {
            if self.forge_press_current(&opened) {
                self.areas
                    .workspace
                    .open
                    .launcher
                    .open_forge(&opened.offered.target.url, cx);
            } else if self.forge_press_selected(&opened) {
                self.toast(
                    self.t.lang.open_targets().open_forge_failed,
                    ToastTone::Error,
                    cx,
                );
            }
        }
        cx.notify();
    }
}

impl State {
    fn discovered(&self, owner: &Owner) -> bool {
        self.discovery
            .as_ref()
            .is_some_and(|read| &read.owner == owner && read.read_at.elapsed() < super::FRESH)
    }
}

pub(super) fn offer(shell: &Shell, cx: &mut Context<'_, Shell>) -> Option<Offer> {
    let owner = shell.forge_owner()?;
    let open = &shell.areas.workspace.open;
    if !open.forge.discovered(&owner)
        && open
            .forge
            .reading
            .as_ref()
            .is_none_or(|read| read.owner != owner)
    {
        let wanted = owner.clone();
        cx.spawn(async move |this, cx| {
            let _gone = this.update(cx, |shell, _cx| shell.read_forge(wanted, None));
        })
        .detach();
    }
    shell.forge_offer(&owner)
}

pub(super) fn button(
    shell: &Shell,
    tokens: &Tokens,
    narrow: bool,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    let offered = offer(shell, cx)?;
    let open = &shell.areas.workspace.open;
    let name = shell
        .t
        .lang
        .open_targets()
        .open_on_forge(offered.site().label());
    let keyed = offered.clone();
    let size = if narrow { 28.0 } else { 26.0 };
    let neutral = tokens.neutral;
    Some(
        div()
            .id("open-on-forge-primary")
            .debug_selector(|| "open-on-forge-primary".to_owned())
            .track_focus(&open.primary_focus)
            .role(gpui::Role::Button)
            .aria_label(name)
            .size(px(size))
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .rounded(px(radius::MD))
            .border_1()
            .border_color(neutral.border_accent)
            .cursor_pointer()
            .hover(move |style| style.bg(neutral.surface2))
            .child(glyph(Glyph::ExternalLink, 16.0, neutral.foreground_muted))
            .on_click(cx.listener(move |shell, _event, _window, _cx| {
                shell.open_header_forge(offered.clone(), None);
            }))
            .on_key_down(cx.listener(move |shell, event, _window, cx| {
                if super::header::activates(event) {
                    shell.open_header_forge(keyed.clone(), None);
                    cx.stop_propagation();
                }
            }))
            .into_any_element(),
    )
}
