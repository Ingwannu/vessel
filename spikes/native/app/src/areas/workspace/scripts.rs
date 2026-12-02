//! Scripts for the selected checkout. The node resolves the checkout and
//! owns approval and runs, while this panel owns only the displayed read.

mod actions;
mod rows;
#[cfg(test)]
mod tests;

use vessel_app_kit::theme::spacing;
use vessel_app_kit::ui::{
    AnyElement, Context, Div, ElementId, InteractiveElement as _, IntoElement as _,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use vessel_app_kit::{Tokens, button};
use vessel_app_link::workspace::{Ask, ScriptRead, ScriptRequestId};
use vessel_app_view::layout::{LayoutKey, OpenIntent, Placement, TabId, Target};
use vessel_app_view::workspace::problem::Problem;
use vessel_proto::NodeId;
use vessel_proto::scripts::ScriptList;

use crate::areas::layout::{self, registry::PanelContext};
use crate::areas::terminal_tabs::{self, ListRevision};
use crate::shell::Shell;

/// Retain only the last inspected panel. Restored tabs can read again.
#[derive(Default)]
pub(super) struct Scripts {
    sequence: ScriptRequestId,
    shown: Option<Read>,
    changing: Option<actions::Pending>,
}

struct Read {
    workspace: LayoutKey,
    tab: TabId,
    source: ScriptRead,
    pending: bool,
    invalidated: bool,
    revision: Option<ListRevision>,
    result: Option<Result<Box<ScriptList>, Problem>>,
}

impl Shell {
    /// Open or reveal the selected workspace's Scripts tab from its menu.
    pub(crate) fn open_scripts(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let Ok(workspace) = layout::current_key(self) else {
            return;
        };
        if let Ok(tab) = self.layout_open_target(
            &workspace,
            Target::Scripts,
            OpenIntent::Reveal,
            Placement::Focused,
            window,
            cx,
        ) {
            self.read_scripts(workspace, tab, window, cx);
        }
    }

    fn read_scripts(
        &mut self,
        workspace: LayoutKey,
        tab: TabId,
        window: &Window,
        cx: &mut Context<'_, Self>,
    ) {
        if !self.layout_tab_matches(&workspace, tab, &Target::Scripts)
            || !self.layout_panel_visible(&workspace, tab, window)
        {
            return;
        }
        let LayoutKey::Session { machine, session } = &workspace else {
            return;
        };
        let revision = terminal_tabs::list_revision(self, &workspace);
        let node = shown_node(self, &workspace);
        let scripts = &mut self.areas.workspace.scripts;
        if scripts
            .shown
            .as_ref()
            .is_some_and(|read| read.workspace == workspace && read.tab == tab && read.pending)
        {
            return;
        }
        scripts.sequence = scripts.sequence.next();
        let ask = ScriptRead {
            id: scripts.sequence,
            session: *session,
            node,
        };
        let machine = machine.as_str().to_owned();
        let result = scripts
            .shown
            .take()
            .filter(|read| {
                read.workspace == workspace && read.tab == tab && read.source.node == node
            })
            .and_then(|read| read.result);
        scripts.shown = Some(Read {
            workspace,
            tab,
            source: ask,
            pending: true,
            invalidated: false,
            revision,
            result,
        });
        self.ask(&machine, Ask::Scripts(ask));
        cx.notify();
    }

    pub(super) fn scripts_read(
        &mut self,
        machine: &str,
        ask: ScriptRead,
        result: Result<Box<ScriptList>, Problem>,
    ) {
        let scripts = &mut self.areas.workspace.scripts;
        let Some(read) = scripts.shown.as_mut().filter(|read| {
            read.source == ask
                && read.pending
                && matches!(&read.workspace, LayoutKey::Session { machine: owner, .. }
                    if machine == owner.as_str())
        }) else {
            return;
        };
        read.pending = false;
        read.result = Some(result);
    }
}

pub(crate) fn panel(
    shell: &Shell,
    panel: &PanelContext<'_>,
    tokens: &Tokens,
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    let state = shown(shell, panel.workspace, panel.tab);
    let updating = should_read(shell, panel.workspace, state);
    if updating {
        let workspace = panel.workspace.clone();
        let tab = panel.tab;
        cx.on_next_frame(window, move |shell, window, cx| {
            refresh(shell, workspace, tab, window, cx);
        });
    }
    let words = shell.words();
    let frame = frame(panel.tab);
    let workspace = panel.workspace.clone();
    let tab = panel.tab;
    let reading = updating || state.is_some_and(|read| read.pending);
    let frame = if reading {
        frame.child(words.labels().loading)
    } else {
        frame.child(
            button(
                "scripts-refresh",
                words.labels().scripts_refresh,
                false,
                tokens,
            )
            .on_click(cx.listener(move |shell, _event, window, cx| {
                shell.read_scripts(workspace.clone(), tab, window, cx);
            })),
        )
    };
    match state.and_then(|read| read.result.as_ref().map(|result| (read, result))) {
        Some((read, Ok(list))) => {
            let controls = (!reading).then(|| actions::Source {
                workspace: read.workspace.clone(),
                tab: read.tab,
                read: read.source,
            });
            frame
                .child(rows::render(shell, list, controls.as_ref(), tokens, cx))
                .into_any_element()
        }
        Some((_, Err(problem))) => frame.child(words.problem(problem)).into_any_element(),
        None => frame.into_any_element(),
    }
}

fn refresh(
    shell: &mut Shell,
    workspace: LayoutKey,
    tab: TabId,
    window: &Window,
    cx: &mut Context<'_, Shell>,
) {
    // A newer refresh may already have taken this revision, or the user
    // may have navigated away before the frame became active.
    if should_read(shell, &workspace, shown(shell, &workspace, tab)) {
        shell.read_scripts(workspace, tab, window, cx);
    }
}

fn shown<'a>(shell: &'a Shell, workspace: &LayoutKey, tab: TabId) -> Option<&'a Read> {
    shell
        .areas
        .workspace
        .scripts
        .shown
        .as_ref()
        .filter(|read| &read.workspace == workspace && read.tab == tab)
}

fn should_read(shell: &Shell, workspace: &LayoutKey, state: Option<&Read>) -> bool {
    let Some(read) = state else {
        return true;
    };
    !read.pending
        && (read.invalidated
            || shown_node(shell, workspace).is_some_and(|node| read.source.node != Some(node))
            || terminal_tabs::list_revision(shell, workspace)
                .is_some_and(|revision| read.revision != Some(revision)))
}

fn shown_node(shell: &Shell, workspace: &LayoutKey) -> Option<NodeId> {
    let LayoutKey::Session { machine, .. } = workspace else {
        return None;
    };
    shell
        .fleet
        .online()
        .find(|host| host.name == machine.as_str())?
        .node
}

fn frame(tab: TabId) -> vessel_app_kit::ui::Stateful<Div> {
    div()
        .id(ElementId::Name(
            format!("workspace-scripts-{}", tab.get()).into(),
        ))
        .size_full()
        .overflow_y_scroll()
        .p(px(spacing::S4))
        .flex()
        .flex_col()
        .gap(px(spacing::S3))
}
