//! GPUI directory rows and folder actions, using the desktop kit's controls.

use gpui::{
    Context, Div, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use vessel_app_kit::{
    ButtonKind, ButtonState, Tokens, Type, TypeExt as _, button_with_kind, flow_sheet::flow_error,
    outline_button, theme::spacing, tokens,
};
use vessel_app_link::paseo::projects::{DirectoryPath, Project};

use super::{FolderAction, ProjectsPage, launch};

impl Render for ProjectsPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let tokens = tokens(cx);
        let ready = self.ready();
        let refresh = outline_button("paseo-projects-refresh", "Refresh", ready, &tokens)
            .debug_selector(|| "paseo-projects-refresh".to_owned())
            .when(ready, |row| {
                row.on_click(cx.listener(|this, _, _, cx| this.refresh(cx)))
            });
        let mut page = div()
            .id("paseo-projects")
            .debug_selector(|| "paseo-projects".to_owned())
            .size_full()
            .min_h_0()
            .p(px(spacing::S4))
            .bg(tokens.bg_base)
            .text_color(tokens.text_primary)
            .flex()
            .flex_col()
            .gap(px(spacing::S4))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(heading("Projects"))
                    .child(refresh),
            );
        if self.generation.is_none() {
            return page
                .child(note("Waiting for the selected host", &tokens))
                .children(self.launch_area(&tokens, cx));
        }
        if let Some(error) = &self.error {
            page = page.child(flow_error(error.clone(), &tokens));
        }
        if self.pending.is_some() {
            page = page.child(note("Loading…", &tokens));
        }
        let projects = pane("paseo-project-list").child(self.project_list(&tokens, cx));
        let details = pane("paseo-project-details")
            .children(self.launch_area(&tokens, cx))
            .children(
                self.selected_project(cx)
                    .map(|project| self.workspace_list(project, &tokens, cx)),
            )
            .child(self.folder_picker(&tokens, cx));
        page.child(
            div()
                .flex()
                .flex_1()
                .min_h_0()
                .gap(px(spacing::S4))
                .child(projects)
                .child(details),
        )
    }
}

impl ProjectsPage {
    fn launch_area(&self, tokens: &Tokens, cx: &Context<'_, Self>) -> Option<Div> {
        let target = launch::target(self.page.selection.read(cx))?;
        if let Some(form) = self.launches.get(&target) {
            return Some(
                div()
                    .debug_selector(|| "paseo-agent-create-draft".to_owned())
                    .child(form.clone()),
            );
        }
        let ready = self.ready();
        Some(
            section().child(
                outline_button("paseo-workspace-new-agent", "New agent", ready, tokens)
                    .debug_selector(|| "paseo-workspace-new-agent".to_owned())
                    .when(ready, |row| {
                        row.on_click(
                            cx.listener(|this, _, window, cx| this.begin_launch(window, cx)),
                        )
                    }),
            ),
        )
    }

    fn project_list(&self, tokens: &Tokens, cx: &Context<'_, Self>) -> Div {
        let mut list = section();
        let Some(projects) = &self.projects else {
            return list;
        };
        if projects.is_empty() {
            return list.child(note("No projects on this host", tokens));
        }
        let selected = self.page.selection.read(cx).project_id.as_deref();
        let ready = self.ready();
        for project in projects {
            let id = project.id.clone();
            let key = format!("paseo-project-{}", id.as_str());
            let active = selected == Some(id.as_str());
            list =
                list.child(
                    section()
                        .child(
                            directory_button(key, project.name.clone(), active, ready, tokens)
                                .when(ready, |row| {
                                    row.on_click(cx.listener(move |this, _, _, cx| {
                                        this.select_project(&id, cx);
                                    }))
                                }),
                        )
                        .child(path_text(&project.root, tokens)),
                );
        }
        #[cfg(target_os = "macos")]
        let list = crate::paseo::macos_frame::observe_project_rows(list);
        list
    }

    fn workspace_list(&self, project: &Project, tokens: &Tokens, cx: &Context<'_, Self>) -> Div {
        let ready = self.ready();
        let selected = self.page.selection.read(cx).workspace_id.as_deref();
        let mut list = section().child(heading("Workspaces"));
        if self.workspaces.is_empty() && ready && self.error.is_none() {
            list = list.child(note("No workspaces in this project", tokens));
        }
        for workspace in &self.workspaces {
            let workspace = workspace.clone();
            let key = format!("paseo-workspace-{}", workspace.id.as_str());
            let active = selected == Some(workspace.id.as_str());
            list =
                list.child(
                    section()
                        .child(path_text(&workspace.directory, tokens))
                        .child(
                            directory_button(key, workspace.name.clone(), active, ready, tokens)
                                .when(ready, |row| {
                                    row.on_click(cx.listener(move |this, _, _, cx| {
                                        this.open_registered(&workspace, cx);
                                    }))
                                }),
                        ),
                );
        }
        if self.next.is_some() {
            list = list.child(
                outline_button(
                    "paseo-workspaces-more",
                    "Load more workspaces",
                    ready,
                    tokens,
                )
                .debug_selector(|| "paseo-workspaces-more".to_owned())
                .when(ready, |row| {
                    row.on_click(cx.listener(|this, _, _, cx| this.load_more(cx)))
                }),
            );
        }
        let root = project.root.clone();
        list.child(
            outline_button(
                "paseo-project-open-root",
                "Open project folder",
                ready,
                tokens,
            )
            .debug_selector(|| "paseo-project-open-root".to_owned())
            .when(ready, |row| {
                row.on_click(cx.listener(move |this, _, _, cx| {
                    this.act_on_folder(FolderAction::OpenWorkspace, root.clone(), cx);
                }))
            }),
        )
    }

    fn folder_picker(&self, tokens: &Tokens, cx: &mut Context<'_, Self>) -> Div {
        let ready = self.ready();
        let mut picker = section()
            .child(heading("Host folders"))
            .child(
                div()
                    .w_full()
                    .debug_selector(|| "paseo-project-folder-field".to_owned())
                    .child(self.query.element(tokens, false, cx)),
            )
            .child(self.folder_controls(tokens, cx));
        if let Some(folders) = &self.folders {
            if folders.is_empty() {
                picker = picker.child(note("No matching folders", tokens));
            }
            for folder in folders {
                let path = folder.as_str().to_owned();
                picker = picker.child(
                    outline_button(format!("paseo-folder-{path}"), path.clone(), ready, tokens)
                        .when(ready, |row| {
                            row.on_click(cx.listener(move |this, _, window, cx| {
                                this.query.set_text(&path, window, cx);
                                cx.notify();
                            }))
                        }),
                );
            }
        }
        picker
    }
    fn folder_controls(&self, tokens: &Tokens, cx: &Context<'_, Self>) -> Div {
        let ready = self.ready();
        let field_has_path = ready && !self.query.text(cx).trim().is_empty();
        let search = outline_button(
            "paseo-project-folders-search",
            "Find folders",
            ready,
            tokens,
        )
        .debug_selector(|| "paseo-project-folders-search".to_owned())
        .when(ready, |row| {
            row.on_click(cx.listener(|this, _, _, cx| this.search(this.query.text(cx), cx)))
        });
        let add = outline_button(
            "paseo-project-add-folder",
            "Add project",
            field_has_path,
            tokens,
        )
        .debug_selector(|| "paseo-project-add-folder".to_owned())
        .when(field_has_path, |row| {
            row.on_click(
                cx.listener(|this, _, _, cx| this.act_on_field(FolderAction::AddProject, cx)),
            )
        });
        let open = outline_button(
            "paseo-project-open-folder",
            "Open workspace",
            field_has_path,
            tokens,
        )
        .debug_selector(|| "paseo-project-open-folder".to_owned())
        .when(field_has_path, |row| {
            row.on_click(
                cx.listener(|this, _, _, cx| this.act_on_field(FolderAction::OpenWorkspace, cx)),
            )
        });

        div()
            .flex()
            .flex_wrap()
            .gap(px(spacing::S2))
            .child(search)
            .child(add)
            .child(open)
    }
}

pub(super) fn heading(label: &'static str) -> Div {
    div().type_(Type::Title).child(label)
}

pub(super) fn note(label: impl Into<gpui::SharedString>, tokens: &Tokens) -> Div {
    div()
        .type_(Type::Meta)
        .text_color(tokens.text_secondary)
        .child(label.into())
}

pub(super) fn section() -> Div {
    div().flex().flex_col().items_start().gap(px(spacing::S2))
}

fn path_text(path: &DirectoryPath, tokens: &Tokens) -> Div {
    note(path.as_str().to_owned(), tokens)
        .max_w_full()
        .overflow_hidden()
        .text_ellipsis()
}

fn directory_button(
    key: String,
    label: String,
    active: bool,
    ready: bool,
    tokens: &Tokens,
) -> gpui::Stateful<Div> {
    let kind = if active {
        ButtonKind::Primary
    } else {
        ButtonKind::Secondary
    };
    let state = if ready {
        ButtonState::Enabled
    } else {
        ButtonState::Disabled
    };
    button_with_kind(key.clone(), label, kind, state, tokens).debug_selector(move || key.clone())
}

fn pane(id: &'static str) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .flex_1()
        .min_w_0()
        .min_h_0()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap(px(spacing::S4))
}
