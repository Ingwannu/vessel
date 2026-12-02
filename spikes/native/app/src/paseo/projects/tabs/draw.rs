//! The real retained workspace strip and its lifecycle confirmation panels.

use gpui::{Context, Div, IntoElement, Render, Window, div, prelude::*, px};
use vessel_app_kit::{
    Tokens, button, flow_sheet::flow_error, outline_button, theme::spacing, tokens,
};
use vessel_app_link::paseo::projects::{
    Workspace,
    lifecycle::{ArchiveRisk, Recovery, RecoveryAction},
};

use super::super::draw::note;
use super::{
    WorkspaceTabs,
    lifecycle::{Panel, Request},
};

impl Render for WorkspaceTabs {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let tokens = tokens(cx);
        let online = self.directory().is_some();
        let mut bar = div()
            .id("paseo-workspace-strip")
            .debug_selector(|| "paseo-workspace-strip".to_owned());
        if self.model.open.is_empty()
            && self.model.archived.is_empty()
            && self.error.is_none()
            && self.lifecycle.message.is_none()
        {
            return bar;
        }
        bar = bar
            .flex()
            .flex_col()
            .gap(px(spacing::S2))
            .px(px(spacing::S3))
            .py(px(spacing::S2))
            .border_b_1()
            .border_color(tokens.border_faint)
            .bg(tokens.bg_shell);
        let mut rows = div().flex().flex_wrap().items_center().gap(px(spacing::S2));
        for mark in &self.model.open {
            if let Some(workspace) = self.resolved.iter().find(|row| row.id == mark.workspace) {
                rows = rows.child(self.tab(workspace, online, &tokens, cx));
            }
        }
        bar.child(rows.child(self.controls(online, &tokens, cx)))
            .children(
                self.error
                    .as_ref()
                    .map(|error| flow_error(error.clone(), &tokens)),
            )
            .children(
                self.lifecycle
                    .message
                    .as_ref()
                    .map(|message| note(message.clone(), &tokens)),
            )
            .children(
                self.hydration
                    .as_ref()
                    .map(|_| note("Loading workspace tabs…", &tokens)),
            )
            .children(
                self.lifecycle
                    .pending
                    .as_ref()
                    .map(|_| note("Waiting for the workspace host…", &tokens)),
            )
            .when(self.lifecycle.archived_open, |bar| {
                bar.child(self.archive_rows(online, &tokens, cx))
            })
            .children(
                self.lifecycle
                    .panel
                    .as_ref()
                    .map(|panel| self.panel(panel, online, &tokens, cx)),
            )
    }
}

impl WorkspaceTabs {
    fn tab(
        &self,
        workspace: &Workspace,
        online: bool,
        tokens: &Tokens,
        cx: &Context<'_, Self>,
    ) -> Div {
        let open = workspace.id.clone();
        let close = workspace.id.clone();
        let selected =
            self.page.selection.read(cx).workspace_id.as_deref() == Some(workspace.id.as_str());
        let id = format!("paseo-workspace-tab-{}", workspace.id.as_str());
        let close_id = format!("paseo-workspace-close-{}", workspace.id.as_str());
        div()
            .flex()
            .items_center()
            .gap(px(spacing::S1))
            .child(
                button(id.clone(), workspace.name.clone(), selected, tokens)
                    .aria_selected(selected)
                    .debug_selector(move || id.clone())
                    .when(online, |tab| {
                        tab.on_click(cx.listener(move |this, _, _, cx| {
                            let _opened = this.open(&open, cx);
                        }))
                    }),
            )
            .child(
                outline_button(close_id.clone(), "Close tab", true, tokens)
                    .aria_label(format!("Close {} tab", workspace.name))
                    .debug_selector(move || close_id.clone())
                    .on_click(cx.listener(move |this, _, _, cx| this.close(&close, cx))),
            )
    }

    fn controls(&self, online: bool, tokens: &Tokens, cx: &Context<'_, Self>) -> Div {
        let ready = online && self.lifecycle.pending.is_none();
        let mut controls = div().flex().flex_wrap().gap(px(spacing::S2));
        if let Some(workspace) = self.current_workspace(cx).cloned() {
            controls = controls.child(
                outline_button(
                    "paseo-archive-workspace",
                    "Archive workspace",
                    ready,
                    tokens,
                )
                .debug_selector(|| "paseo-archive-workspace".to_owned())
                .when(ready, |row| {
                    row.on_click(cx.listener(move |this, _, _, cx| {
                        this.ask_lifecycle(Request::Risk(workspace.clone()), cx);
                    }))
                }),
            );
        }
        if !self.model.archived.is_empty() {
            controls = controls.child(
                outline_button(
                    "paseo-archived-workspaces",
                    "Archived workspaces",
                    true,
                    tokens,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.lifecycle.archived_open = !this.lifecycle.archived_open;
                    this.lifecycle.clear_confirmation();
                    cx.notify();
                })),
            );
        }
        controls.child(
            outline_button(
                "paseo-refresh-workspace-tabs",
                "Refresh tabs",
                ready,
                tokens,
            )
            .when(ready, |row| {
                row.on_click(cx.listener(|this, _, _, cx| this.reload(cx)))
            }),
        )
    }

    fn archive_rows(&self, online: bool, tokens: &Tokens, cx: &Context<'_, Self>) -> Div {
        let ready = online && self.lifecycle.pending.is_none();
        let mut rows = div().flex().flex_wrap().gap(px(spacing::S2));
        for mark in &self.model.archived {
            let mark = mark.clone();
            let key = format!("paseo-inspect-workspace-{}", mark.workspace.as_str());
            let name = self
                .lifecycle
                .names
                .get(&mark.workspace)
                .map_or(mark.workspace.as_str(), String::as_str);
            let label = format!("Inspect {name}");
            rows = rows.child(
                outline_button(key.clone(), label, ready, tokens)
                    .debug_selector(move || key.clone())
                    .when(ready, |row| {
                        row.on_click(cx.listener(move |this, _, _, cx| {
                            this.ask_lifecycle(Request::Inspect(mark.clone()), cx);
                        }))
                    }),
            );
        }
        rows
    }

    fn panel(&self, panel: &Panel, online: bool, tokens: &Tokens, cx: &Context<'_, Self>) -> Div {
        let ready = online && self.lifecycle.pending.is_none();
        let body = match panel {
            Panel::Archive { target, risk } => archive_panel(target, risk, ready, tokens, cx),
            Panel::Recovery { mark, state } => match state {
                Recovery::Recoverable {
                    workspace_name,
                    action,
                    branch,
                    ..
                } => {
                    let mark = mark.clone();
                    let action = match action {
                        RecoveryAction::Unarchive => "Restore existing directory",
                        RecoveryAction::Restore => "Recreate managed worktree",
                    };
                    let description = branch.as_ref().map_or_else(
                        || action.to_owned(),
                        |branch| format!("{action} · {branch}"),
                    );
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(spacing::S2))
                        .child(note(format!("{workspace_name} · {description}"), tokens))
                        .child(
                            outline_button(
                                "paseo-restore-workspace",
                                "Restore workspace",
                                ready,
                                tokens,
                            )
                            .debug_selector(|| "paseo-restore-workspace".to_owned())
                            .when(ready, |row| {
                                row.on_click(cx.listener(move |this, _, _, cx| {
                                    this.ask_lifecycle(Request::Restore(mark.clone()), cx);
                                }))
                            }),
                        )
                }
                Recovery::Unavailable { message, .. } => flow_error(message.clone(), tokens),
            },
        };
        body.child(
            outline_button("paseo-cancel-workspace-lifecycle", "Cancel", true, tokens).on_click(
                cx.listener(|this, _, _, cx| {
                    this.lifecycle.clear_confirmation();
                    cx.notify();
                }),
            ),
        )
    }
}

fn archive_panel(
    target: &Workspace,
    risk: &ArchiveRisk,
    ready: bool,
    tokens: &Tokens,
    cx: &Context<'_, WorkspaceTabs>,
) -> Div {
    let request_target = target.clone();
    let request_risk = risk.clone();
    let mut confirmation = div().flex().flex_wrap().gap(px(spacing::S2)).child(note(
        format!(
            "Archive {}? This stops its agents and terminals and may remove its managed worktree.",
            target.name
        ),
        tokens,
    ));
    if risk.dirty {
        confirmation =
            confirmation.child(flow_error("The host reports uncommitted changes.", tokens));
    }
    if let Some(ahead) = risk.ahead.filter(|count| *count > 0) {
        confirmation = confirmation.child(flow_error(
            format!("The host reports {ahead} unpushed commits."),
            tokens,
        ));
    }
    confirmation.child(
        outline_button(
            "paseo-confirm-workspace-archive",
            "Confirm archive",
            ready,
            tokens,
        )
        .debug_selector(|| "paseo-confirm-workspace-archive".to_owned())
        .when(ready, |row| {
            row.on_click(cx.listener(move |this, _, _, cx| {
                this.ask_lifecycle(
                    Request::Archive {
                        target: request_target.clone(),
                        risk: request_risk.clone(),
                    },
                    cx,
                );
            }))
        }),
    )
}
