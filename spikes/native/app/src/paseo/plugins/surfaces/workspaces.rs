//! The pinned sidebar example's project/workspace navigation on the selected
//! host. The existing directory client and shared selection own its effects.

use gpui::AppContext as _;
use gpui::{AnyView, Task};
use vessel_app_kit::theme::spacing::{S2, S3};
use vessel_app_kit::ui::{
    App, Context, FluentBuilder as _, IntoElement, ParentElement as _, Render, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use vessel_app_kit::{Tokens, Type, TypeExt as _, outline_button, tokens};
use vessel_app_link::paseo::{
    projects::{
        DirectoryError, Project, ProjectDirectory, ProjectId, WorkspaceCursor, WorkspacePage,
    },
    transport::{PaseoConnection, PaseoGeneration},
};
use vessel_app_view::localization::Plugins as Words;

use super::super::super::{PageContext, projects};
use super::super::{Read, Translator};

pub(super) fn mount(
    page: &PageContext,
    generation: PaseoGeneration,
    words: Option<&'static Translator>,
    cx: &mut App,
) -> AnyView {
    cx.new(|cx| Sidebar::new(page.clone(), generation, words, cx))
        .into()
}

struct Sidebar {
    page: PageContext,
    generation: PaseoGeneration,
    words: Option<&'static Translator>,
    projects: Read<Vec<Project>>,
    selected: Option<ProjectId>,
    workspaces: Read<WorkspacePage>,
    pending: Option<Task<()>>,
}

impl Sidebar {
    fn new(
        page: PageContext,
        generation: PaseoGeneration,
        words: Option<&'static Translator>,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        let mut sidebar = Self {
            page,
            generation,
            words,
            projects: Read::Loading,
            selected: None,
            workspaces: Read::Loading,
            pending: None,
        };
        sidebar.load_projects(cx);
        sidebar
    }

    fn load_projects(&mut self, cx: &mut Context<'_, Self>) {
        self.projects = Read::Loading;
        let directory = ProjectDirectory::new(self.page.client.clone(), self.generation);
        let request = self
            .page
            .runtime
            .spawn(async move { directory.projects().await });
        self.pending = Some(cx.spawn(async move |this, cx| {
            let reply = request.await.ok().and_then(Result::ok);
            let _closed = this.update(cx, |page, cx| {
                if page.is_current() {
                    page.pending = None;
                    page.projects = reply.map_or(Read::Failed, Read::Ready);
                    cx.notify();
                }
            });
        }));
        cx.notify();
    }

    fn load_workspaces(
        &mut self,
        project: ProjectId,
        cursor: Option<WorkspaceCursor>,
        cx: &mut Context<'_, Self>,
    ) {
        if self.pending.is_some() || !self.is_current() {
            return;
        }
        self.selected = Some(project.clone());
        let append = cursor.is_some();
        if !append {
            self.workspaces = Read::Loading;
        }
        let directory = ProjectDirectory::new(self.page.client.clone(), self.generation);
        let request = self
            .page
            .runtime
            .spawn(async move { directory.workspaces(&project, cursor.as_ref()).await });
        self.pending = Some(cx.spawn(async move |this, cx| {
            let reply = request.await.ok();
            let _closed = this.update(cx, |page, cx| {
                if page.is_current() {
                    page.pending = None;
                    page.show_workspaces(reply, append);
                    cx.notify();
                }
            });
        }));
        cx.notify();
    }

    fn show_workspaces(
        &mut self,
        reply: Option<Result<WorkspacePage, DirectoryError>>,
        append: bool,
    ) {
        match reply {
            Some(Ok(next)) => {
                if append && let Read::Ready(current) = &mut self.workspaces {
                    current.entries.extend(next.entries);
                    current.next = next.next;
                } else {
                    self.workspaces = Read::Ready(next);
                }
            }
            Some(Err(_)) | None => self.workspaces = Read::Failed,
        }
    }

    fn is_current(&self) -> bool {
        matches!(&*self.page.client.connection().borrow(), PaseoConnection::Connected { generation, .. } if *generation == self.generation)
    }
}

impl Render for Sidebar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let tokens = tokens(cx);
        let rows = self.words.map(|translator| {
            let words = translator.plugins();
            div()
                .flex()
                .flex_wrap()
                .gap(px(S3))
                .child(self.project_rows(words, &tokens, cx))
                .child(self.workspace_rows(words, &tokens, cx))
        });
        div().children(rows)
    }
}

impl Sidebar {
    fn project_rows(
        &self,
        words: Words<'_>,
        tokens: &Tokens,
        cx: &mut Context<'_, Self>,
    ) -> gpui::Div {
        let rows = column().child(
            div()
                .type_(Type::Label)
                .child(words.paseo_native_projects().to_owned()),
        );
        match &self.projects {
            Read::Loading => rows.child(words.loading().to_owned()),
            Read::Failed => rows
                .child(words.paseo_native_read_failed().to_owned())
                .child(
                    outline_button(
                        "paseo-plugin-sidebar-projects-retry",
                        words.retry().to_owned(),
                        true,
                        tokens,
                    )
                    .on_click(cx.listener(|page, _, _, cx| page.load_projects(cx))),
                ),
            Read::Ready(projects) if projects.is_empty() => {
                rows.child(words.paseo_native_no_projects().to_owned())
            }
            Read::Ready(projects) => rows.children(projects.iter().map(|project| {
                let id = project.id.clone();
                let enabled = self.pending.is_none();
                outline_button(
                    SharedString::from(format!("paseo-plugin-sidebar-project-{}", id.as_str())),
                    project.name.clone(),
                    enabled,
                    tokens,
                )
                .when(enabled, |button| {
                    button.on_click(cx.listener(move |page, _, _, cx| {
                        page.load_workspaces(id.clone(), None, cx);
                    }))
                })
            })),
        }
    }

    fn workspace_rows(
        &self,
        words: Words<'_>,
        tokens: &Tokens,
        cx: &mut Context<'_, Self>,
    ) -> gpui::Div {
        let rows = column().child(
            div()
                .type_(Type::Label)
                .child(words.paseo_native_workspaces().to_owned()),
        );
        let Some(project) = self.selected.clone() else {
            return rows.child(words.paseo_native_choose_project().to_owned());
        };
        match &self.workspaces {
            Read::Loading => rows.child(words.loading().to_owned()),
            Read::Failed => rows
                .child(words.paseo_native_read_failed().to_owned())
                .child(
                    outline_button(
                        "paseo-plugin-sidebar-workspaces-retry",
                        words.retry().to_owned(),
                        true,
                        tokens,
                    )
                    .on_click(cx.listener(move |page, _, _, cx| {
                        page.load_workspaces(project.clone(), None, cx);
                    })),
                ),
            Read::Ready(page) if page.entries.is_empty() => {
                rows.child(words.paseo_native_no_workspaces().to_owned())
            }
            Read::Ready(page) => rows
                .children(page.entries.iter().map(|workspace| {
                    let selected = workspace.clone();
                    outline_button(
                        SharedString::from(format!(
                            "paseo-plugin-sidebar-workspace-{}",
                            workspace.id.as_str()
                        )),
                        workspace.name.clone(),
                        true,
                        tokens,
                    )
                    .on_click(cx.listener(move |page, _, _, cx| {
                        if page.is_current() {
                            projects::select_opened(&page.page.selection, &selected, cx);
                        }
                    }))
                }))
                .children(page.next.as_ref().map(|cursor| {
                    let cursor = cursor.clone();
                    let enabled = self.pending.is_none();
                    outline_button(
                        "paseo-plugin-sidebar-more",
                        words.paseo_native_more().to_owned(),
                        enabled,
                        tokens,
                    )
                    .when(enabled, |button| {
                        button.on_click(cx.listener(move |page, _, _, cx| {
                            page.load_workspaces(project.clone(), Some(cursor.clone()), cx);
                        }))
                    })
                })),
        }
    }
}

fn column() -> gpui::Div {
    div().flex().flex_col().flex_1().gap(px(S2))
}
