//! The retained assistant reply can request one local directory handoff.
//! Bind the rendered row to its original presentation before and after the
//! metadata lookup so a delayed press or answer cannot follow a newer chat.

use std::path::PathBuf;
use std::sync::Arc;

use vessel_app_kit::chat_markdown::actions::{
    Actions, Href, InlineLinkKind, RecognizedLink, Source,
};
use vessel_app_kit::ui::Context;
use vessel_app_view::connection::ConnectionContext;
use vessel_app_view::layout::LayoutActionContext;
use vessel_app_view::timeline::EntryKind;
use vessel_app_view::toasts::ToastTone;
use vessel_app_view::workspace::markdown_paths::AssistantFolder;
use vessel_proto::EventSeq;

use super::Seat;
use super::area::Shown;
use crate::areas::workspace::{FolderResolution, LocalDirectoryLauncher};
use crate::{routes::Route, shell::Shell};

#[derive(Default)]
pub(super) struct FolderClicks {
    opening: Arc<()>,
    // A newer press or closing this conversation supersedes the lookup.
    pending: Option<gpui::Task<()>>,
}

#[derive(PartialEq, Eq)]
struct Owner {
    conversation: Shown,
    layout: Option<LayoutActionContext>,
    connection: Option<ConnectionContext>,
    local: bool,
    root: Option<PathBuf>,
}

impl Owner {
    fn current(shell: &Shell, shown: &Shown) -> Option<Self> {
        if shell.route != Route::Session {
            return None;
        }
        let active = shell.areas.session.open.as_ref()?;
        if active.machine != shown.machine || active.session != shown.session {
            return None;
        }
        let machine = shell
            .fleet
            .machines
            .iter()
            .find(|machine| machine.name == shown.machine);
        let connection = machine.and_then(vessel_app_view::Machine::connection_context);
        let local = connection.as_ref().is_some_and(|connection| {
            shell.on_this_computer(Some(connection.node()))
                && active
                    .binding
                    .as_ref()
                    .is_some_and(|binding| binding.admits(connection, shown.session))
        });
        let root = machine
            .and_then(|machine| {
                machine
                    .sessions
                    .iter()
                    .find(|card| card.session == shown.session)
            })
            .and_then(|card| card.detail.cwd.as_deref())
            .map(PathBuf::from);
        Some(Self {
            conversation: shown.clone(),
            layout: shell.layout_action_context(),
            connection,
            local,
            root,
        })
    }

    fn windows_workspace(&self) -> bool {
        self.root
            .as_deref()
            .is_some_and(AssistantFolder::windows_workspace)
    }
}

pub(super) struct Message {
    seat: Seat,
    opening: Arc<()>,
    owner: Owner,
    index: usize,
    seq: EventSeq,
    revision: u32,
}

impl Message {
    pub(super) fn capture(shell: &Shell, seat: &Seat, index: usize) -> Option<Arc<Self>> {
        let area = seat.get(shell)?;
        let entry = area.timeline.entries().get(index)?;
        let owner = Owner::current(shell, area.shown.as_ref()?)?;
        Some(Arc::new(Self {
            seat: seat.clone(),
            opening: Arc::clone(&area.folder_links.opening),
            owner,
            index,
            seq: entry.seq,
            revision: entry.rev,
        }))
    }

    fn is_current(&self, shell: &Shell) -> bool {
        self.seat.get(shell).is_some_and(|area| {
            Arc::ptr_eq(&area.folder_links.opening, &self.opening)
                && !area.timeline.rewound(self.index)
                && area
                    .timeline
                    .entries()
                    .get(self.index)
                    .is_some_and(|entry| {
                        entry.seq == self.seq
                            && entry.rev == self.revision
                            && matches!(entry.kind, EntryKind::Message { .. })
                    })
                && area
                    .shown
                    .as_ref()
                    .and_then(|shown| Owner::current(shell, shown))
                    .as_ref()
                    == Some(&self.owner)
        })
    }

    fn open(
        self: &Arc<Self>,
        link: AssistantFolder,
        shell: &mut Shell,
        cx: &mut Context<'_, Shell>,
    ) {
        if !self.is_current(shell) {
            return;
        }
        if let Some(area) = self.seat.get_mut(shell) {
            area.folder_links.pending = None;
        }
        let Some(root) = self.owner.root.clone() else {
            unavailable(shell, &link, cx);
            return;
        };
        if link.inside(&root) {
            return;
        }
        let Some(launcher) = self
            .owner
            .connection
            .as_ref()
            .filter(|_| self.owner.local && root.is_absolute())
            .and_then(|connection| shell.local_directory_launcher(connection))
        else {
            unavailable(shell, &link, cx);
            return;
        };
        let pending = Arc::clone(self).launch(link, root, launcher, cx);
        if let Some(area) = self.seat.get_mut(shell) {
            area.folder_links.pending = Some(pending);
        }
    }

    fn launch(
        self: Arc<Self>,
        link: AssistantFolder,
        root: PathBuf,
        launcher: LocalDirectoryLauncher,
        cx: &mut Context<'_, Shell>,
    ) -> gpui::Task<()> {
        let launcher = Arc::new(launcher);
        let probe = Arc::clone(&launcher);
        let requested = link.clone();
        cx.spawn(async move |this, cx| {
            let resolved = cx
                .background_executor()
                .spawn(async move { probe.resolve(&requested, &root) })
                .await;
            let dispatch = this.update(cx, |shell, cx| {
                if !self.is_current(shell) {
                    return None;
                }
                match resolved {
                    FolderResolution::Outside(path) => Some((path, cx.graphical_environment())),
                    FolderResolution::Inside => None,
                    FolderResolution::Unavailable => {
                        unavailable(shell, &link, cx);
                        None
                    }
                }
            });
            let Ok(Some((path, environment))) = dispatch else {
                return;
            };
            let result = cx
                .background_executor()
                .spawn(async move { launcher.open(&path, environment) })
                .await;
            if let Err(error) = result {
                tracing::warn!(%error, "desktop declined to open a directory");
                let _closed = this.update(cx, |shell, cx| self.launch_failed(&link, shell, cx));
            }
        })
    }

    fn launch_failed(
        &self,
        link: &AssistantFolder,
        shell: &mut Shell,
        cx: &mut Context<'_, Shell>,
    ) {
        if self.is_current(shell) {
            unavailable(shell, link, cx);
        }
    }
}

fn unavailable(shell: &mut Shell, link: &AssistantFolder, cx: &mut Context<'_, Shell>) {
    let text = shell
        .t
        .lang
        .open_targets()
        .folder_outside_workspace(&link.label());
    shell.toast(text, ToastTone::Error, cx);
}

pub(super) fn actions(message: Option<Arc<Message>>, cx: &Context<'_, Shell>) -> Actions {
    let shell = cx.entity().downgrade();
    let windows = message
        .as_ref()
        .is_some_and(|source| source.owner.windows_workspace());
    Actions::new(move |href: Href, _window, cx| {
        let text = href.as_str();
        if text.split_once(':').is_some_and(|(scheme, _)| {
            matches!(
                scheme.to_ascii_lowercase().as_str(),
                "http" | "https" | "mailto"
            )
        }) {
            if href.standard_click() || href.middle_click() {
                cx.open_url(text);
            }
            return;
        }
        if href.standard_click()
            && let Some(message) = &message
            && let Some(link) =
                AssistantFolder::parse(text, href.source() == Source::Authored, windows)
        {
            let _closed = shell.update(cx, |shell, cx| message.open(link, shell, cx));
        }
    })
    .with_inline_links(if windows {
        inferred_windows
    } else {
        inferred_posix
    })
}

fn inferred_windows(text: &str, kind: InlineLinkKind) -> Vec<RecognizedLink> {
    inferred(text, kind, true)
}

fn inferred_posix(text: &str, kind: InlineLinkKind) -> Vec<RecognizedLink> {
    inferred(text, kind, false)
}

fn inferred(text: &str, kind: InlineLinkKind, windows_workspace: bool) -> Vec<RecognizedLink> {
    let mut offset = 0usize;
    let recognize = |token: &str| {
        let start = offset;
        offset = offset.saturating_add(token.len());
        let token = token.trim_end();
        let _parsed = AssistantFolder::parse(token, false, windows_workspace)?;
        RecognizedLink::new(text, start..start.saturating_add(token.len()), token)
    };
    match kind {
        InlineLinkKind::Code => std::iter::once(text).filter_map(recognize).collect(),
        InlineLinkKind::Text => text
            .split_inclusive(char::is_whitespace)
            .filter_map(recognize)
            .collect(),
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
