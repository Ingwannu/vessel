//! Tabbed Add Project navigation on one admitted host. The existing forms
//! still own their replies, so switching tabs never retargets a mutation.

use std::collections::HashMap;

use vessel_app_kit::segmented::{SegmentSize, segment, segmented};
use vessel_app_kit::theme::spacing;
use vessel_app_kit::ui::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, KeyDownEvent,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, Window, div, point, px,
};
use vessel_app_kit::{Editability, Tokens, button};
use vessel_app_view::workspace::add_flow::model::{Flow, PageId, PageKind};
use vessel_app_view::workspace::add_flow::rows::RowAction;
use vessel_app_view::workspace::words::add_flow::AddFlowWords;

use super::{Open, reads_tilde, render};
use crate::shell::Shell;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Tab {
    Existing,
    Clone,
    NewFolder,
}

const TABS: [Tab; 3] = [Tab::Existing, Tab::Clone, Tab::NewFolder];

impl Tab {
    const fn id(self) -> &'static str {
        match self {
            Self::Existing => "add-flow-tab-existing",
            Self::Clone => "add-flow-tab-clone",
            Self::NewFolder => "add-flow-tab-new-folder",
        }
    }

    const fn label(self, words: &AddFlowWords) -> &'static str {
        match self {
            Self::Existing => words.existing_tab,
            Self::Clone => words.clone_tab,
            Self::NewFolder => words.new_folder_tab,
        }
    }

    fn open(self, flow: &mut Flow, machine: &str, parent: &str) {
        match self {
            Self::Existing => flow.open_directory_search(machine),
            Self::Clone => flow.open_github_search(machine),
            Self::NewFolder => flow.open_new_directory_name(machine, parent),
        }
    }

    fn offered(self, flow: &Flow) -> bool {
        flow.machine().is_some_and(|host| match self {
            Self::Existing => host.can_add_project,
            Self::Clone => host.can_clone,
            Self::NewFolder => host.can_create_directory,
        })
    }
}

#[derive(Default)]
pub(super) struct Tabs {
    pub(super) current: Option<Tab>,
    saved: HashMap<Tab, Flow>,
    /// Last edited target for this sheet and physical host.
    pub(super) clone_parent: String,
}

impl Tabs {
    pub(super) fn switch(&mut self, flow: &mut Flow, tab: Tab, machine: &str, parent: &str) {
        if self.current == Some(tab) {
            return;
        }
        let machines = flow.machines.clone();
        let mut next = self.saved.remove(&tab).unwrap_or_else(|| {
            let mut next = Flow::open(machines.clone(), Some(machine));
            tab.open(&mut next, machine, parent);
            next
        });
        next.set_machines(machines, Some(machine));
        let previous = std::mem::replace(flow, next);
        if let Some(previous_tab) = self.current.replace(tab) {
            let _saved = self.saved.insert(previous_tab, previous);
        }
    }

    pub(super) fn switch_host(&mut self, flow: &mut Flow, machine: &str, parent: &str) {
        let machines = flow.machines.clone();
        let rehost = |tab: Tab, draft: &Flow| {
            let mut next = Flow::open(machines.clone(), Some(machine));
            tab.open(&mut next, machine, parent);
            next.set_field(draft.page().field.clone());
            next
        };
        for (tab, draft) in &mut self.saved {
            *draft = rehost(*tab, draft);
        }
        parent.clone_into(&mut self.clone_parent);
        let active = *self.current.get_or_insert(Tab::Existing);
        *flow = rehost(active, flow);
    }

    pub(super) fn clear_cached_selection(&mut self) {
        for flow in self.saved.values_mut() {
            flow.clear_selection();
        }
    }
}

pub(super) fn parent(open: &Open) -> Option<String> {
    match &open.flow.page().kind {
        PageKind::GithubSearch { .. } => Some(open.tabs.clone_parent.clone()),
        PageKind::NewDirectoryName { parent, .. } => Some(parent.clone()),
        PageKind::Host
        | PageKind::Method { .. }
        | PageKind::DirectorySearch { .. }
        | PageKind::GithubLocation { .. }
        | PageKind::NewDirectoryParent { .. } => None,
    }
}

impl Shell {
    /// A page was opened or shown again: the field takes its text and
    /// placeholder and the keys, its folders are asked.
    pub(super) fn add_flow_shown(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let host = self.add_flow_host();
        let words = self.t.lang.add_flow();
        let sheet = &mut self.areas.workspace.add_flow;
        let Some(open) = &mut sheet.open else {
            return;
        };
        open.show_page(host);
        let page = open.flow.page();
        let placeholder = words.placeholder(page.kind.id()).unwrap_or_default();
        sheet.field.set_placeholder(placeholder, window, cx);
        // Named by what it asks for; the method page's hidden field, which
        // only keeps the keys, by the page's title.
        let name = words
            .placeholder(page.kind.id())
            .unwrap_or_else(|| words.page_title(page.kind.id()));
        sheet.field.set_accessible_label(name, cx);
        sheet.field.set_editability(Editability::Editable, cx);
        sheet.field.set_text(&page.field, window, cx);
        sheet.location.set_editability(Editability::Editable, cx);
        sheet
            .location
            .set_placeholder(words.choose_destination, window, cx);
        sheet
            .location
            .set_accessible_label(words.choose_destination, cx);
        if let Some(location) = parent(open) {
            sheet.location.set_text(&location, window, cx);
        }
        sheet.field.focus(window, cx);
        sheet
            .scroll
            .set_offset(point(px(spacing::S0), px(spacing::S0)));
        self.add_flow_search();
        cx.notify();
    }

    pub(super) fn add_flow_tab_parent(&self, machine: &str) -> String {
        self.add_flow_connection(machine)
            .and_then(|host| {
                self.areas
                    .workspace
                    .add_flow
                    .last_clone_parent
                    .get(&host.node())
                    .cloned()
            })
            .unwrap_or_else(|| {
                if reads_tilde(self.protocol_of(machine)) {
                    "~".to_owned()
                } else {
                    String::new()
                }
            })
    }

    fn add_flow_switch_tab(&mut self, tab: Tab, window: &mut Window, cx: &mut Context<'_, Self>) {
        let Some(machine) = self
            .areas
            .workspace
            .add_flow
            .open
            .as_ref()
            .and_then(|open| open.flow.page().kind.machine())
            .map(str::to_owned)
        else {
            return;
        };
        let parent = self.add_flow_tab_parent(&machine);
        let Some(open) = &mut self.areas.workspace.add_flow.open else {
            return;
        };
        if !open.tabbed || open.flow.page().submitting || open.tabs.current == Some(tab) {
            return;
        }
        open.tabs.switch(&mut open.flow, tab, &machine, &parent);
        self.add_flow_shown(window, cx);
    }

    // Fleet updates can arrive without a window. Use the ordinary host
    // selection once the sheet renders again and can focus its editor.
    pub(super) fn add_flow_initial_host(
        &mut self,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(open) = self.areas.workspace.add_flow.open.as_ref() else {
            return;
        };
        if open.tabs.current.is_some() {
            return;
        }
        if let Some(machine) = open
            .flow
            .machines
            .iter()
            .find(|machine| open.preferred.as_deref() == Some(machine.name.as_str()))
            .or_else(|| open.flow.machines.first())
            .map(|machine| machine.name.clone())
        {
            self.add_flow_switch_host(&machine, window, cx);
        }
    }

    pub(super) fn add_flow_switch_host(
        &mut self,
        machine: &str,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self.add_flow_connection(machine).is_none() {
            return;
        }
        let parent = self.add_flow_tab_parent(machine);
        let Some(open) = &mut self.areas.workspace.add_flow.open else {
            return;
        };
        if open.flow.page().submitting || open.flow.page().kind.machine() == Some(machine) {
            return;
        }
        open.tabs.switch_host(&mut open.flow, machine, &parent);
        self.add_flow_shown(window, cx);
    }

    pub(super) fn add_flow_shortcut(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let modifiers = event.keystroke.modifiers;
        let only_mod = if cfg!(target_os = "macos") {
            modifiers.platform && !modifiers.control
        } else {
            modifiers.control && !modifiers.platform
        };
        if !only_mod || modifiers.alt || modifiers.shift {
            return;
        }
        let tab = match event.keystroke.key.as_str() {
            "1" => Tab::Existing,
            "2" => Tab::Clone,
            "3" => Tab::NewFolder,
            _ => return,
        };
        self.add_flow_switch_tab(tab, window, cx);
        cx.stop_propagation();
    }

    pub(super) fn add_flow_location_typed(&mut self, text: String, cx: &mut Context<'_, Self>) {
        let Some(open) = &mut self.areas.workspace.add_flow.open else {
            return;
        };
        if open.flow.page().submitting {
            return;
        }
        match open.tabs.current {
            Some(Tab::Clone) => open.tabs.clone_parent = text,
            Some(Tab::NewFolder) => open.flow.set_directory_parent(text),
            Some(Tab::Existing) | None => return,
        }
        cx.notify();
    }

    fn add_flow_admitted(&self, open: &Open) -> bool {
        open.host.is_some() && self.add_flow_host() == open.host
    }

    pub(super) fn add_flow_submit_row(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let (rows, _, active) = render::action_rows(self);
        let Some(row) = active.and_then(|active| rows.into_iter().nth(active)) else {
            return;
        };
        if row.disabled {
            return;
        }
        let open = self.areas.workspace.add_flow.open.as_ref();
        if open.is_some_and(|open| {
            open.tabs
                .current
                .is_some_and(|tab| !tab.offered(&open.flow) || !self.add_flow_admitted(open))
        }) {
            return;
        }
        if let Some(open) = open
            && open.tabbed
            && let RowAction::Repository(repository) = &row.action
        {
            let parent = open.tabs.clone_parent.trim();
            if !parent.is_empty() {
                self.add_flow_clone_repository(
                    repository,
                    parent.to_owned(),
                    PageId::GithubSearch,
                    cx,
                );
            }
            return;
        }
        self.add_flow_choose(row.action, window, cx);
    }

    pub(super) fn add_flow_pick_row(
        &mut self,
        index: usize,
        id: &str,
        action: RowAction,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if let Some(open) = &mut self.areas.workspace.add_flow.open
            && open.tabbed
            && matches!(action, RowAction::AddPath(_) | RowAction::Repository(_))
        {
            if !open.flow.page().submitting {
                open.flow.select_row(index, id.to_owned());
                cx.notify();
            }
            return;
        }
        self.add_flow_choose(action, window, cx);
    }

    pub(super) fn add_flow_primary(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        if self
            .areas
            .workspace
            .add_flow
            .open
            .as_ref()
            .is_some_and(|open| {
                open.flow.page().kind.id() == PageId::NewDirectoryName
                    && !open.flow.page().submitting
                    && (!open.tabbed
                        || (self.add_flow_admitted(open)
                            && open
                                .flow
                                .machine()
                                .is_some_and(|machine| machine.can_create_directory)))
            })
        {
            self.add_flow_create(cx);
        } else {
            self.add_flow_submit_row(window, cx);
        }
    }
}

pub(super) fn controls(
    open: &Open,
    words: &AddFlowWords,
    tokens: &Tokens,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    if !open.tabbed || open.flow.page().kind.machine().is_none() {
        return None;
    }
    let enabled = !open.flow.page().submitting;
    let tabs = segmented(SegmentSize::Medium).children(TABS.into_iter().map(|tab| {
        let chosen = open.tabs.current == Some(tab);
        let item = segment(
            tab.id(),
            tab.label(words),
            chosen,
            enabled,
            SegmentSize::Medium,
            tokens,
        );
        if enabled {
            item.on_click(cx.listener(move |shell, _event, window, cx| {
                shell.add_flow_switch_tab(tab, window, cx);
            }))
        } else {
            item
        }
    }));
    let hosts = if open.flow.machines.len() > 1
        || (open.host.is_none() && !open.flow.machines.is_empty())
    {
        Some(
            segmented(SegmentSize::Small).children(open.flow.machines.iter().map(|host| {
                let name = host.name.clone();
                let chosen = open.flow.page().kind.machine() == Some(name.as_str());
                let item = segment(
                    format!("add-flow-host-{name}"),
                    host.label.clone(),
                    chosen,
                    enabled,
                    SegmentSize::Small,
                    tokens,
                );
                if enabled {
                    item.on_click(cx.listener(move |shell, _event, window, cx| {
                        shell.add_flow_switch_host(&name, window, cx);
                    }))
                } else {
                    item
                }
            })),
        )
    } else {
        None
    };
    Some(
        div()
            .flex()
            .flex_col()
            .child(tabs)
            .children(hosts)
            .into_any_element(),
    )
}

pub(super) fn primary(
    shell: &Shell,
    open: &Open,
    words: &AddFlowWords,
    tokens: &Tokens,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    let tab = open.tabs.current?;
    let (_, _, active) = render::action_rows(shell);
    let page = open.flow.page();
    let available = tab.offered(&open.flow) && open.host.is_some() && !page.submitting;
    let enabled = available
        && match tab {
            Tab::Existing => active.is_some(),
            Tab::Clone => active.is_some() && !open.tabs.clone_parent.trim().is_empty(),
            Tab::NewFolder => {
                !page.field.trim().is_empty()
                    && matches!(&page.kind, PageKind::NewDirectoryName { parent, .. } if !parent.trim().is_empty())
            }
        };
    let label = match tab {
        Tab::Existing => words.open_project,
        Tab::Clone => words.clone_project,
        Tab::NewFolder => words.new_folder_tab,
    };
    let action = if enabled {
        button("add-flow-submit", label, true, tokens)
            .on_click(cx.listener(|shell, _event, window, cx| shell.add_flow_primary(window, cx)))
    } else {
        vessel_app_kit::button_with_kind(
            "add-flow-submit",
            label,
            vessel_app_kit::ButtonKind::Primary,
            vessel_app_kit::ButtonState::Disabled,
            tokens,
        )
    };
    let mut actions = div().flex().gap(px(spacing::S2));
    if tab == Tab::Existing
        && available
        && open
            .flow
            .machine()
            .is_some_and(|machine| machine.can_browse)
        && let Some(machine) = page.kind.machine().map(str::to_owned)
    {
        actions = actions.child(
            button("add-flow-browse", words.browse, false, tokens)
                .debug_selector(|| "add-flow-browse".to_owned())
                .on_click(cx.listener(move |shell, _event, _window, cx| {
                    shell.add_flow_browse(&machine, cx);
                })),
        );
    }
    Some(actions.child(action).into_any_element())
}
