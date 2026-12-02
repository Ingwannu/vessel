//! One typed panel registration point. Resource state belongs to the owning area.
#[cfg(test)]
pub(crate) mod retirement;
use crate::shell::Shell;
use vessel_app_kit::Tokens;
use vessel_app_kit::theme::spacing;
use vessel_app_kit::ui::{
    AnyElement, Context, Div, FluentBuilder as _, InteractiveElement, IntoElement,
    ParentElement as _, Styled as _, Window, div, px,
};
use vessel_app_view::layout::{LayoutKey, PaneId, TabId, Target};

/// Focus is supplied by the host; hidden panes never claim terminal input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PanelFocus {
    Focused,
    Background,
}
/// The single immutable adapter context passed to feature-owned renderers.
pub(crate) struct PanelContext<'a> {
    /// The owning pane layout. A draft hosted by a legacy session layout
    /// carries its canonical workspace key in the target.
    pub(crate) workspace: &'a LayoutKey,
    /// Current host pane; moving does not change resource identity.
    pub(crate) pane: PaneId,
    /// Stable presentation identity across moves/sheets.
    pub(crate) tab: TabId,
    /// Feature-owned target, fully typed.
    pub(crate) target: &'a Target,
    /// Whether it may claim keyboard/view focus.
    pub(crate) focus: PanelFocus,
}
/// The existing selected-agent body is built only after the host's visibility
/// check. A function pointer adds no captured context or alternate resource store.
pub(crate) type AgentRenderer = fn(&Shell, &Tokens, &mut Window, &mut Context<'_, Shell>) -> Div;

/// The existing agent renderer is consumed once; other owners register here.
pub(super) fn render(
    shell: &Shell,
    panel: &PanelContext<'_>,
    agent: &mut Option<AgentRenderer>,
    tokens: &Tokens,
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    if !shell.layout_tab_matches(panel.workspace, panel.tab, panel.target)
        || !shell.layout_panel_visible(panel.workspace, panel.tab, window)
    {
        return div().into_any_element();
    }
    let body = match panel.target {
        Target::Agent(session)
            if super::key(shell).as_ref() == Ok(panel.workspace)
                && shell
                    .areas
                    .session
                    .open
                    .as_ref()
                    .is_some_and(|open| open.session == *session) =>
        {
            agent
                .take()
                .map_or_else(div, |render| render(shell, tokens, window, cx))
                .into_any_element()
        }
        Target::Draft(_) | Target::WorkspaceDraft(_) => {
            crate::areas::draft::workspace_panel(shell, panel, tokens, window, cx)
        }
        Target::Terminal(_) => crate::areas::terminal_tabs::panel(shell, panel, tokens, window, cx),
        Target::Scripts => {
            crate::areas::workspace::scripts::panel(shell, panel, tokens, window, cx)
        }
        Target::NewTab => super::new_tab::panel(
            shell,
            &super::new_tab::Owner::Tab(panel.workspace.clone(), panel.tab),
            tokens,
            window,
            cx,
        ),
        Target::Agent(_)
        | Target::ProviderSubagent { .. }
        | Target::Browser(_)
        | Target::Changes
        | Target::Files
        | Target::PullRequest
        | Target::File { .. }
        | Target::WorkingDiff
        | Target::Plugin { .. }
        | Target::Setup(_)
        | Target::CommitDiff(_) => div()
            .p(px(spacing::S4))
            .child(shell.words.layout().panel_unavailable().to_owned())
            .into_any_element(),
    };
    div()
        .id(vessel_app_kit::ui::ElementId::Name(
            format!(
                "panel-{:?}-{}-{}",
                panel.workspace,
                panel.pane.get(),
                panel.tab.get()
            )
            .into(),
        ))
        .size_full()
        .min_w_0()
        .min_h_0()
        .when(
            panel.focus == PanelFocus::Focused,
            InteractiveElement::occlude,
        )
        .child(body)
        .into_any_element()
}
