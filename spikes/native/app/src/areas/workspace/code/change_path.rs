//! Working diff row actions share the displayed comparison's checkout.
//!
//! Keep the guarded comparison at the row and menu boundaries. A delayed
//! input after switching checkout or comparison must not act on a former row.

use std::rc::Rc;

use vessel_app_kit::assets::Glyph;
use vessel_app_kit::menu::{MenuHandlers, MenuItem, MenuState, menu as draw_menu};
use vessel_app_kit::ui::{AnyElement, ClipboardItem, Context, Pixels, Point, Window};
use vessel_app_kit::{Tokens, breakpoint};
use vessel_proto::workspace::{ChangeStatus, DiffScope, RelPath};

use super::{Shell, Summary, download, shown_source::ShownChangesContext};

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;

#[derive(Clone)]
pub(super) struct Target {
    source: ShownChangesContext,
    path: RelPath,
}

impl Target {
    pub(super) fn capture(shell: &Shell, path: &RelPath) -> Option<Self> {
        let source = shell.shown_changes_context()?;
        if matches!(source.comparison, DiffScope::Commit { .. }) {
            return None;
        }
        Some(Self {
            source,
            path: path.clone(),
        })
    }

    fn current(&self, shell: &Shell) -> bool {
        shell.shown_changes_is_current(&self.source)
    }

    pub(super) fn download_source(&self, shell: &Shell) -> Option<download::Source> {
        if !self.current(shell) || !shell.code_panels_offered() {
            return None;
        }
        let Summary::Ready(summary) = &shell.areas.workspace.code.changes.summary else {
            return None;
        };
        summary
            .files
            .iter()
            .any(|file| {
                file.path == self.path
                    && !matches!(file.status, ChangeStatus::Deleted | ChangeStatus::Unknown)
            })
            .then(|| download::Source::Changes(self.source.clone()))
    }
}

pub(super) struct PathMenu {
    menu: MenuState,
    target: Option<Target>,
}

impl PathMenu {
    pub(super) fn new(cx: &mut Context<'_, Shell>) -> Self {
        Self {
            menu: MenuState::new(cx),
            target: None,
        }
    }

    pub(super) fn close(&mut self) {
        self.menu.close();
        self.target = None;
    }
}

impl Shell {
    pub(super) fn open_changed_path_menu(
        &mut self,
        target: Target,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if !target.current(self) {
            return;
        }
        let changes = &mut self.areas.workspace.code.changes;
        changes.close_changes_menus();
        changes.path_menu.target = Some(target);
        changes.path_menu.menu.open(at, window, cx);
        cx.notify();
    }

    fn copy_changed_relative_path(&self, target: &Target, cx: &mut Context<'_, Self>) {
        if target.current(self) {
            cx.write_to_clipboard(ClipboardItem::new_string(target.path.as_str().to_owned()));
        }
    }
}

pub(super) fn menu(
    shell: &Shell,
    tokens: &Tokens,
    window: &Window,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    let paths = &shell.areas.workspace.code.changes.path_menu;
    if !paths.menu.is_open() {
        return None;
    }
    let target = paths.target.as_ref()?;
    let labels = shell.words().labels();
    let mut copy = MenuItem::new(labels.copy_relative_path).with_leading(Glyph::Copy);
    copy.disabled = !target.current(shell);
    let mut items = vec![copy];
    if target.download_source(shell).is_some() {
        items.push(MenuItem::new(labels.download).with_leading(Glyph::Download));
    }
    let target = target.clone();
    let handlers = MenuHandlers {
        state: |shell: &mut Shell| &mut shell.areas.workspace.code.changes.path_menu.menu,
        chose: Rc::new(move |shell: &mut Shell, index, _window, cx| match index {
            0 => shell.copy_changed_relative_path(&target, cx),
            1 => {
                if let Some(source) = target.download_source(shell) {
                    shell.choose_download(target.path.clone(), Some(source), cx);
                }
            }
            _ => {}
        }),
    };
    draw_menu(
        "changes-path-menu",
        &paths.menu,
        &items,
        &handlers,
        tokens,
        breakpoint::phone(window),
        cx,
    )
}
