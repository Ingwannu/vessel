//! Register real domain mounts and retain their views across navigation. The
//! shell supplies only a host-scoped context; each page owns its protocol.

use gpui::{AnyView, App, Window};

use super::{
    PageContext, agents, changes, files, notices, plugins, projects, schedules, settings, terminal,
};

type Mount = fn(&PageContext, &mut Window, &mut App) -> AnyView;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Route {
    Hosts,
    Projects,
    Agents,
    Terminal,
    Files,
    Changes,
    Settings,
    Schedules,
    Notifications,
    Usage,
    Plugins,
}

impl Route {
    pub(super) const ALL: [Self; 11] = [
        Self::Hosts,
        Self::Projects,
        Self::Agents,
        Self::Terminal,
        Self::Files,
        Self::Changes,
        Self::Settings,
        Self::Schedules,
        Self::Notifications,
        Self::Usage,
        Self::Plugins,
    ];

    pub(super) const fn label(self) -> &'static str {
        match self {
            Self::Hosts => "Hosts",
            Self::Projects => "Projects",
            Self::Agents => "Agents",
            Self::Terminal => "Terminal",
            Self::Files => "Files",
            Self::Changes => "Changes",
            Self::Settings => "Settings",
            Self::Schedules => "Schedules",
            Self::Notifications => "Notifications",
            Self::Usage => "Usage",
            Self::Plugins => "Plugins",
        }
    }

    const fn mount(self) -> Option<Mount> {
        Some(match self {
            Self::Hosts => return None,
            Self::Projects => projects::mount,
            Self::Agents => agents::mount,
            Self::Terminal => terminal::mount,
            Self::Files => files::mount,
            Self::Changes => changes::mount,
            Self::Settings => settings::mount,
            Self::Schedules => schedules::mount,
            Self::Notifications => notices::mount,
            Self::Usage => notices::mount_usage,
            Self::Plugins => plugins::mount,
        })
    }
}

pub(super) struct Pages(Vec<(Route, AnyView)>);

impl Pages {
    pub(super) fn new(page: &PageContext, window: &mut Window, cx: &mut App) -> Self {
        // The notifications page begins following a replayless feed at mount.
        // Retain all entities so switching tabs also preserves drafts and editors.
        Self(
            Route::ALL
                .into_iter()
                .filter_map(|route| route.mount().map(|mount| (route, mount(page, window, cx))))
                .collect(),
        )
    }

    pub(super) fn get(&self, wanted: Route) -> Option<AnyView> {
        self.0
            .iter()
            .find_map(|(route, view)| (*route == wanted).then(|| view.clone()))
    }
}
