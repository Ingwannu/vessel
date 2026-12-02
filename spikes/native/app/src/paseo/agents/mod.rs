//! GPUI page for the selected host's agents, history and composer.

mod draw;

use std::{collections::HashMap, sync::Arc};

use gpui::{AnyView, App, AppContext as _, Context, Entity, Subscription, Task, Window};
use vessel_app_kit::VirtualList;
use vessel_app_link::paseo::{
    agents::{Agent, Entry, Feed, Status, Timeline, Update},
    composer::{AgentId, interaction::Snapshot},
    transport::{PaseoConnection, PaseoGeneration},
};

use vessel_app_view::prefs::{Appearance, CodeSize, InterfaceSize};

use super::{
    PageContext, Selection,
    composer::{AgentActivity, Composer},
    settings::local_preferences::{self, LocalPreferences},
};

pub(super) fn mount(page: &PageContext, window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| AgentPane::new(page.clone(), window, cx)).into()
}

struct AgentPane {
    page: PageContext,
    selection: Selection,
    feed: Feed,
    generation: Option<PaseoGeneration>,
    agents: HashMap<String, Agent>,
    composers: HashMap<String, Entity<Composer>>,
    timeline: Option<Timeline>,
    list: VirtualList,
    geometry: TimelineGeometry,
    older_pending: bool,
    timeline_error: bool,
    _updates: Task<()>,
    _selection: Subscription,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct TimelineGeometry {
    width: Option<u16>,
    interface_size: InterfaceSize,
    code_size: CodeSize,
}

impl TimelineGeometry {
    fn read(cx: &App) -> Self {
        let appearance = local_preferences::preferences(cx)
            .map_or_else(Appearance::default, |prefs| prefs.appearance);
        Self {
            width: appearance.content_width.points(),
            interface_size: appearance.interface_size,
            code_size: appearance.code_size,
        }
    }
}

impl AgentPane {
    fn new(page: PageContext, window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        let (feed, mut updates) = Feed::start(page.client.clone(), &page.runtime);
        let selection = page.selection.read(cx).clone();
        feed.select(selected_agent(&selection).map(str::to_owned));
        let update_task = cx.spawn_in(window, async move |this, cx| {
            while let Some(update) = updates.recv().await {
                if this
                    .update_in(cx, |pane, window, cx| pane.apply(update, window, cx))
                    .is_err()
                {
                    break;
                }
            }
        });
        let selection_subscription =
            cx.observe(&page.selection, |pane, _, cx| pane.selection_changed(cx));
        let geometry = TimelineGeometry::read(cx);
        cx.observe_global::<LocalPreferences>(|pane, cx| {
            let next = TimelineGeometry::read(cx);
            if pane.geometry != next {
                // Remeasure at the retained anchor. A layout edit must not
                // recreate the history list or move the reader to its end.
                pane.list.changed(0..pane.list.rows());
                pane.geometry = next;
            }
            cx.notify();
        })
        .detach();
        Self {
            page,
            selection,
            feed,
            generation: None,
            agents: HashMap::new(),
            composers: HashMap::new(),
            timeline: None,
            list: VirtualList::new(true),
            geometry,
            older_pending: false,
            timeline_error: false,
            _updates: update_task,
            _selection: selection_subscription,
        }
    }

    fn selection_changed(&mut self, cx: &mut Context<'_, Self>) {
        let next = self.page.selection.read(cx).clone();
        if next == self.selection {
            return;
        }
        // A retained composer may outlive this selection's render. Revoke its
        // action authority before the next selection can mount.
        if let Some(previous) = selected_agent(&self.selection)
            && let Some(composer) = self.composers.get(previous)
        {
            composer.update(cx, Composer::hide_interactions);
        }
        if selected_agent(&next) != selected_agent(&self.selection)
            || next.workspace_id != self.selection.workspace_id
            || next.workspace_cwd != self.selection.workspace_cwd
        {
            self.timeline = None;
            self.timeline_error = false;
            self.older_pending = false;
            self.list = VirtualList::new(true);
            self.feed.select(selected_agent(&next).map(str::to_owned));
        }
        self.selection = next;
        cx.notify();
    }

    fn choose(&self, id: Option<String>, cx: &mut Context<'_, Self>) {
        self.page.selection.update(cx, |selection, cx| {
            if selection.agent_id != id {
                selection.agent_id = id;
                cx.notify();
            }
        });
    }

    fn current_generation(&self) -> Option<PaseoGeneration> {
        match &*self.page.client.connection().borrow() {
            PaseoConnection::Connected { generation, .. } => Some(*generation),
            PaseoConnection::Connecting | PaseoConnection::Disconnected { .. } => None,
        }
    }

    fn apply(&mut self, update: Update, window: &mut Window, cx: &mut Context<'_, Self>) {
        let current = self.current_generation();
        match update {
            Update::Offline => {
                self.generation = None;
                self.older_pending = false;
                self.sync_composers(window, cx);
            }
            Update::Directory { generation, agents } if Some(generation) == current => {
                self.generation = Some(generation);
                self.agents = agents
                    .into_iter()
                    .map(|agent| (agent.id.clone(), agent))
                    .collect();
                self.sync_composers(window, cx);
            }
            Update::Upsert { generation, agent } if Some(generation) == current => {
                self.update_composer(&agent.id, Some(&agent), window, cx);
                let _previous = self.agents.insert(agent.id.clone(), agent);
            }
            Update::Remove {
                generation,
                agent_id,
            } if Some(generation) == current => {
                self.update_composer(&agent_id, None, window, cx);
                let _removed = self.agents.remove(&agent_id);
                if selected_agent(&self.selection) == Some(agent_id.as_str()) {
                    self.choose(None, cx);
                }
            }
            Update::Timeline {
                generation,
                agent_id,
                history,
            } if Some(generation) == current
                && selected_agent(&self.selection) == Some(agent_id.as_str()) =>
            {
                self.apply_history(history);
                self.older_pending = false;
                self.timeline_error = false;
            }
            Update::TimelineUnavailable {
                generation,
                agent_id,
            } if Some(generation) == current
                && selected_agent(&self.selection) == Some(agent_id.as_str()) =>
            {
                self.older_pending = false;
                self.timeline_error = true;
            }
            Update::Directory { .. }
            | Update::Upsert { .. }
            | Update::Remove { .. }
            | Update::Timeline { .. }
            | Update::TimelineUnavailable { .. } => return,
        }
        cx.notify();
    }

    fn sync_composers(&self, window: &mut Window, cx: &mut Context<'_, Self>) {
        for id in self.composers.keys() {
            self.update_composer(id, self.agents.get(id), window, cx);
        }
    }

    fn update_composer(
        &self,
        id: &str,
        agent: Option<&Agent>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if let Some(composer) = self.composers.get(id) {
            let generation = self
                .generation
                .filter(|generation| Some(*generation) == self.current_generation());
            let activity = generation
                .and(agent)
                .map_or(AgentActivity::Unknown, activity);
            let interactions = self.selected_interactions(id, agent, generation);
            composer.update(cx, |composer, cx| {
                composer.set_activity_on(activity, generation, window, cx);
                composer.set_interactions(interactions, window, cx);
            });
        }
    }

    fn selected_interactions(
        &self,
        id: &str,
        agent: Option<&Agent>,
        generation: Option<PaseoGeneration>,
    ) -> Option<(PaseoGeneration, Snapshot)> {
        let agent = agent?;
        if selected_agent(&self.selection) != Some(id)
            || agent.provider_unavailable
            || !matches_workspace(agent, &self.selection)
        {
            return None;
        }
        Some((generation?, agent.interactions.clone()))
    }

    fn selected_composer(
        &mut self,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Option<Entity<Composer>> {
        let agent = selected_agent(&self.selection).and_then(|id| self.agents.get(id))?;
        if !matches_workspace(agent, &self.selection) {
            return None;
        }
        let id = agent.id.clone();
        if let Some(composer) = self.composers.get(&id) {
            // Reopening a retained editor does not require another agent
            // update. Restore controls from the latest valid cached snapshot.
            let generation = self
                .generation
                .filter(|generation| Some(*generation) == self.current_generation());
            let interactions = self.selected_interactions(&id, Some(agent), generation);
            composer.update(cx, |composer, cx| {
                composer.set_interactions(interactions, window, cx);
            });
            return Some(composer.clone());
        }
        let composer = cx.new(|cx| {
            Composer::new(
                self.page.client.clone(),
                AgentId::new(id.clone()),
                self.page.runtime.clone(),
                window,
                cx,
            )
        });
        let _previous = self.composers.insert(id.clone(), composer.clone());
        self.update_composer(&id, self.agents.get(&id), window, cx);
        Some(composer)
    }

    fn apply_history(&mut self, history: Timeline) {
        if let Some(previous) = self
            .timeline
            .as_ref()
            .filter(|previous| previous.epoch == history.epoch)
        {
            replace_rows(&self.list, &previous.rows, &history.rows);
        } else {
            self.list = VirtualList::new(true);
            self.list.reset(history.rows.len());
        }
        self.timeline = Some(history);
    }

    fn read_older(&mut self, cx: &mut Context<'_, Self>) {
        if let Some(id) = selected_agent(&self.selection) {
            self.older_pending = self.feed.older(id.to_owned());
            cx.notify();
        }
    }

    fn retry_history(&mut self, cx: &mut Context<'_, Self>) {
        if let Some(id) = selected_agent(&self.selection)
            && self.feed.retry(id.to_owned())
        {
            self.timeline_error = false;
            cx.notify();
        }
    }
}

fn selected_agent(selection: &Selection) -> Option<&str> {
    selection
        .workspace_id
        .as_ref()
        .and(selection.agent_id.as_deref())
}

fn matches_workspace(agent: &Agent, selection: &Selection) -> bool {
    if agent.archived_at.is_some() {
        return false;
    }
    match (&agent.workspace_id, &selection.workspace_id) {
        (Some(agent), Some(selected)) => agent == selected,
        (None, Some(_)) => selection.workspace_cwd.as_deref() == Some(agent.cwd.as_str()),
        _ => false,
    }
}

fn activity(agent: &Agent) -> AgentActivity {
    if agent.provider_unavailable || agent.archived_at.is_some() {
        return AgentActivity::Unknown;
    }
    match agent.status {
        Status::Running => AgentActivity::Running,
        Status::Idle | Status::Error | Status::Closed => AgentActivity::Ready,
        Status::Initializing | Status::Unknown => AgentActivity::Unknown,
    }
}

fn replace_rows(list: &VirtualList, old: &[Arc<Entry>], new: &[Arc<Entry>]) {
    let prefix = old
        .iter()
        .zip(new)
        .take_while(|(old, new)| old.seq_start == new.seq_start)
        .count();
    let suffix = old
        .iter()
        .skip(prefix)
        .rev()
        .zip(new.iter().skip(prefix).rev())
        .take_while(|(old, new)| old.seq_start == new.seq_start)
        .count();
    let old_end = old.len().saturating_sub(suffix);
    let new_end = new.len().saturating_sub(suffix);
    if prefix != old_end || prefix != new_end {
        list.splice(prefix..old_end, new_end.saturating_sub(prefix));
    }
    // Existing rows may grow while their sequence key stays put. Mark their
    // measurements stale without losing the person's reading position.
    for (index, (old, new)) in old.iter().take(prefix).zip(new).enumerate() {
        if !Arc::ptr_eq(old, new) {
            list.changed(index..index.saturating_add(1));
        }
    }
    for (index, (old, new)) in
        (new_end..).zip(old.iter().skip(old_end).zip(new.iter().skip(new_end)))
    {
        if !Arc::ptr_eq(old, new) {
            list.changed(index..index.saturating_add(1));
        }
    }
}
