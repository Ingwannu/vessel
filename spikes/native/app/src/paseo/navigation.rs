//! Register real domain mounts and retain their views across navigation. The
//! shell supplies only a host-scoped context; each page owns its protocol.

use gpui::{AnyView, App, Entity, Window};
use vessel_app_view::localization::Translator;

use super::{
    PageContext, agents, browser, changes, files, notices, plugins, projects, schedules, settings,
    terminal,
};

type Mount = fn(&PageContext, &mut Window, &mut App) -> AnyView;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Route {
    Hosts,
    Projects,
    Agents,
    Terminal,
    Files,
    Browser,
    Changes,
    Settings,
    Schedules,
    Notifications,
    Usage,
    Plugins,
}

impl Route {
    pub(super) const ALL: [Self; 12] = [
        Self::Hosts,
        Self::Projects,
        Self::Agents,
        Self::Terminal,
        Self::Files,
        Self::Browser,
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
            Self::Browser => "Browser",
            Self::Changes => "Changes",
            Self::Settings => "Settings",
            Self::Schedules => "Schedules",
            Self::Notifications => "Notifications",
            Self::Usage => "Usage",
            Self::Plugins => "Plugins",
        }
    }

    pub(super) fn title(self, words: Option<&'static Translator>) -> &'static str {
        let Some(words) = words else {
            return self.label();
        };
        let settings = words.settings_frame();
        match self {
            Self::Hosts => self.label(),
            Self::Projects => settings.projects_section(),
            Self::Agents => settings.agents_section(),
            Self::Terminal => settings.terminal_section(),
            Self::Files => settings.files_section(),
            Self::Browser => settings.browser_section(),
            Self::Changes => words.layout().changes(),
            Self::Settings => settings.title(),
            Self::Schedules => words.sidebar().schedules(),
            Self::Notifications => settings.notifications_section(),
            Self::Usage => settings.usage_section(),
            Self::Plugins => settings.plugins_section(),
        }
    }

    const fn mount(self) -> Option<Mount> {
        Some(match self {
            Self::Hosts | Self::Projects => return None,
            Self::Agents => agents::mount,
            Self::Terminal => terminal::mount,
            Self::Files => files::mount,
            Self::Browser => browser::mount,
            Self::Changes => changes::mount,
            Self::Settings => settings::mount,
            Self::Schedules => schedules::mount,
            Self::Notifications => notices::mount,
            Self::Usage => notices::mount_usage,
            Self::Plugins => plugins::mount,
        })
    }
}

pub(super) struct Pages {
    projects: Entity<projects::ProjectsPage>,
    other: Vec<(Route, AnyView)>,
}

impl Pages {
    pub(super) fn new(page: &PageContext, window: &mut Window, cx: &mut App) -> Self {
        // The notifications page begins following a replayless feed at mount.
        // Retain all entities so switching tabs also preserves drafts and editors.
        Self {
            projects: projects::mount(page, window, cx),
            other: Route::ALL
                .into_iter()
                .filter_map(|route| route.mount().map(|mount| (route, mount(page, window, cx))))
                .collect(),
        }
    }

    pub(super) fn projects(&self) -> &Entity<projects::ProjectsPage> {
        &self.projects
    }

    pub(super) fn get(&self, wanted: Route) -> Option<AnyView> {
        if wanted == Route::Projects {
            return Some(self.projects.clone().into());
        }
        self.other
            .iter()
            .find_map(|(route, view)| (*route == wanted).then(|| view.clone()))
    }
}
