//! Shared pane adapter; renderers own content and lifecycle, never docking state.
mod action_context;
mod actions;
mod book;
mod compact;
mod draft_tab;
mod draw;
// The existing Explorer host must adopt this projection with its real renderer.
#[cfg(test)]
mod explorer;
mod file_guard;
mod focus;
mod header;
mod keyboard_menu;
mod launch;
mod menu;
mod new_tab;
// The desktop coordinator removes this exact staging attribute with its real caller.
#[cfg(test)]
mod preferences;
mod queries;
pub(crate) mod registry;
mod rename;
mod resize;
// The product cutover removes this gate together with converted global storage.
#[cfg(test)]
pub(crate) mod residents;
mod sheets;
mod tab_menu;
mod workspace_menu;

use crate::shell::Shell;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use vessel_app_kit::MenuState;
use vessel_app_kit::ui::{App, Context, Window};
use vessel_app_view::layout::{
    HostAlias, Layout, LayoutError, LayoutKey, LayoutMode, PaneId, TabId,
};

pub(crate) use draw::frame;
pub(crate) use keyboard_menu::is_context_menu_key;
pub(crate) use rename::LayoutRoute;
pub(crate) use workspace_menu::title::display_name as workspace_display_name;
pub(crate) use workspace_menu::{Header as WorkspaceMenuHeader, trigger as workspace_menu_trigger};

/// Presentation retained across navigation; buffers stay with feature owners.
pub(crate) struct LayoutArea {
    #[cfg(test)]
    retirements: registry::retirement::Owners,
    book: RefCell<Option<BTreeMap<LayoutKey, Layout>>>,
    remembered_draft: Option<draft_tab::RememberedDraft>,
    menu: MenuState,
    tips: vessel_app_kit::Tooltips,
    tip_places: RefCell<BTreeMap<(PaneId, header::Control), vessel_app_kit::tooltip::Place>>,
    rename_ticket: vessel_app_view::layout::RenameTicket,
    menu_tab: Option<(LayoutKey, TabId)>,
    /// Where the tab menu was opened: the tab strip or the compact switcher.
    menu_surface: menu::Surface,
    /// Where each strip tab was drawn: the keyboard's tab menu opens under
    /// it (`keyboard_menu`).
    tab_places: RefCell<BTreeMap<TabId, vessel_app_kit::tooltip::Place>>,
    /// The compact workspace header (TRACKER 789).
    compact: compact::Compact,
    /// The workspace "…" menu at both widths (TRACKER 795).
    workspace_menu: workspace_menu::WorkspaceMenu,
    /// The New tab panels' keys (TRACKER 336).
    new_tab: new_tab::Keys,
    /// The pane header's "+" and "…" menus (one open at a time).
    header_menu: MenuState,
    header_menu_for: Option<header::HeaderMenu>,
    maximized: Option<(LayoutKey, PaneId)>,
    drop_preview: Cell<Option<(PaneId, vessel_app_view::layout::Position)>>,
    tab_drop_preview: Cell<Option<(TabId, vessel_app_view::layout::TabInsertion)>>,
    resizing: std::rc::Rc<Cell<Option<vessel_app_view::layout::GroupId>>>,
}
impl LayoutArea {
    /// Where `tab` was drawn in a strip (empty until it is).
    fn tab_place(&self, tab: TabId) -> vessel_app_kit::tooltip::Place {
        std::rc::Rc::clone(
            self.tab_places
                .borrow_mut()
                .entry(tab)
                .or_insert_with(|| std::rc::Rc::new(Cell::new(None))),
        )
    }

    pub(crate) fn new(cx: &mut App) -> Self {
        Self {
            #[cfg(test)]
            retirements: registry::retirement::Owners::new(),
            book: RefCell::new(None),
            remembered_draft: None,
            menu: MenuState::new(cx),
            tips: vessel_app_kit::Tooltips::new(),
            tip_places: RefCell::new(BTreeMap::new()),
            rename_ticket: vessel_app_view::layout::RenameTicket::ZERO,
            menu_tab: None,
            menu_surface: menu::Surface::Strip,
            tab_places: RefCell::new(BTreeMap::new()),
            compact: compact::Compact::new(cx),
            workspace_menu: workspace_menu::WorkspaceMenu::new(cx),
            new_tab: new_tab::Keys::new(cx),
            header_menu: MenuState::new(cx),
            header_menu_for: None,
            maximized: None,
            drop_preview: Cell::new(None),
            tab_drop_preview: Cell::new(None),
            resizing: std::rc::Rc::new(Cell::new(None)),
        }
    }
}
pub(crate) use workspace_menu::workspace_path;

/// The shown workspace's layout key (a session's today), for the areas
/// that own a panel's resource (the terminal tabs).
pub(crate) fn current_key(shell: &Shell) -> Result<LayoutKey, LayoutError> {
    key(shell)
}
/// Read `key`'s layout without changing the book; a layout not kept reads
/// as `T`'s default.
pub(crate) fn read_layout<T: Default>(
    shell: &Shell,
    key: &LayoutKey,
    read: impl FnOnce(&Layout) -> T,
) -> T {
    initialized(shell);
    shell
        .areas
        .layout
        .book
        .borrow()
        .as_ref()
        .and_then(|book| book.get(key))
        .map(read)
        .unwrap_or_default()
}
fn key(shell: &Shell) -> Result<LayoutKey, LayoutError> {
    let open = shell
        .areas
        .session
        .open
        .as_ref()
        .ok_or(LayoutError::InvalidState)?;
    Ok(LayoutKey::Session {
        machine: HostAlias::parse(&open.machine)?,
        session: open.session,
    })
}
// The kit's phone form (sheets, touch sizes) and the layout's Compact switch
// at one width, as Paseo's compact does (below `md`, 600; TRACKER 798). The
// view cannot depend on the kit, so the app, which sees both, holds them
// equal here.
const _: () = assert!(
    vessel_app_kit::breakpoint::PHONE.to_bits()
        == vessel_app_view::layout::COMPACT_LAYOUT_WIDTH.to_bits()
);

pub(crate) fn mode(window: &Window) -> LayoutMode {
    LayoutMode::for_width(
        f32::from(window.viewport_size().width),
        !cfg!(any(target_os = "android", target_os = "ios")),
    )
}
fn initialized(shell: &Shell) {
    if shell.areas.layout.book.borrow().is_none() {
        let entries = shell
            .prefs
            .layouts
            .iter()
            .map(|entry| (entry.key.clone(), entry.layout.clone()))
            .collect();
        *shell.areas.layout.book.borrow_mut() = Some(entries);
    }
}
fn with_layout<T>(
    shell: &Shell,
    change: impl FnOnce(&mut Layout) -> Result<T, LayoutError>,
) -> Result<T, LayoutError> {
    let key = key(shell)?;
    with_layout_at(shell, &key, change)
}
fn with_layout_at<T>(
    shell: &Shell,
    key: &LayoutKey,
    change: impl FnOnce(&mut Layout) -> Result<T, LayoutError>,
) -> Result<T, LayoutError> {
    initialized(shell);
    let mut book = shell.areas.layout.book.borrow_mut();
    let book = book.as_mut().ok_or(LayoutError::InvalidState)?;
    // Copy metadata only: neither failed batches nor a failed first open may
    // publish a partial target or manufacture an empty workspace entry.
    let mut next = book.get(key).cloned().unwrap_or_default();
    let value = change(&mut next)?;
    if let Some(previous) = book.get(key) {
        file_guard::preserve(previous, &next)?;
    }
    let _previous = book.insert(key.clone(), next);
    Ok(value)
}

impl Shell {
    fn layout_result(&mut self, result: Result<(), LayoutError>, cx: &mut Context<'_, Self>) {
        match result {
            Ok(()) => {
                initialized(self);
                if let Some(book) = self.areas.layout.book.borrow().as_ref() {
                    self.prefs.layouts = book
                        .iter()
                        .map(|(key, layout)| {
                            vessel_app_view::layout::RememberedLayout::new(key.clone(), layout)
                        })
                        .collect();
                }
                self.command(vessel_app_link::Command::SavePrefs(Box::new(
                    self.prefs.clone(),
                )));
            }
            Err(LayoutError::Modified) => {
                self.notice = Some(self.words.layout().modified().to_owned());
            }
            Err(
                LayoutError::InvalidIdentity
                | LayoutError::MissingPane
                | LayoutError::MissingTab
                | LayoutError::UnsupportedHost
                | LayoutError::SplitsUnavailable
                | LayoutError::TreeTooDeep
                | LayoutError::InvalidState
                | LayoutError::Exhausted,
            ) => self.notice = Some(self.words.layout().refused().to_owned()),
        }
        cx.notify();
    }
}
