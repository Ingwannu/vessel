//! Native contribution view framing. Plugin response strings are plain text.

use vessel_app_kit::theme::spacing::{S2, S3};
use vessel_app_kit::ui::{
    Context, Div, FluentBuilder as _, ParentElement as _, StatefulInteractiveElement as _,
    Styled as _, div, px,
};
use vessel_app_kit::{Tokens, Type, TypeExt as _, outline_button};
use vessel_app_link::paseo::plugins::{CounterValue, ListedAgents, NativeContribution};
use vessel_app_view::localization::Plugins as Words;

use super::{Body, Open, Plugins, Read};

pub(in super::super) fn label(route: NativeContribution, words: Words<'_>) -> &str {
    match route {
        NativeContribution::HostAgents => words.paseo_native_host_agents(),
        NativeContribution::WorkspaceSidebar => words.paseo_native_workspace_sidebar(),
        NativeContribution::WorkspaceCounter => words.paseo_native_counter(),
    }
}

pub(in super::super) fn render(
    open: &Open,
    words: Words<'_>,
    tokens: &Tokens,
    cx: &mut Context<'_, Plugins>,
) -> Div {
    let back = outline_button(
        "paseo-plugin-surface-back",
        words.paseo_back().to_owned(),
        true,
        tokens,
    )
    .on_click(cx.listener(|page, _, _, cx| {
        page.close_surface();
        cx.notify();
    }));
    let (route, body) = match &open.body {
        Body::HostAgents(state) => (
            NativeContribution::HostAgents,
            agents(state.as_ref(), words, tokens, cx),
        ),
        Body::WorkspaceSidebar(sidebar) => (
            NativeContribution::WorkspaceSidebar,
            div().child(sidebar.clone()),
        ),
        Body::Counter {
            workspace,
            last,
            state,
        } => (
            NativeContribution::WorkspaceCounter,
            counter(
                workspace.is_some(),
                last.as_ref(),
                state.as_ref(),
                words,
                tokens,
                cx,
            ),
        ),
    };
    div()
        .flex()
        .flex_col()
        .gap(px(S3))
        .child(div().child(back))
        .child(
            div()
                .type_(Type::Title)
                .child(label(route, words).to_owned()),
        )
        .child(body)
}

fn agents(
    state: Option<&Read<ListedAgents>>,
    words: Words<'_>,
    tokens: &Tokens,
    cx: &mut Context<'_, Plugins>,
) -> Div {
    let enabled = !matches!(state, Some(Read::Loading));
    let list = outline_button(
        "paseo-plugin-host-agents-list",
        words.paseo_native_list_agents().to_owned(),
        enabled,
        tokens,
    )
    .when(enabled, |button| {
        button.on_click(cx.listener(|page, _, _, cx| page.run_surface(cx)))
    });
    let body = div().flex().flex_col().gap(px(S2)).child(div().child(list));
    match state {
        None => body,
        Some(Read::Loading) => body.child(words.paseo_native_request_pending().to_owned()),
        Some(Read::Failed) => body.child(words.paseo_native_read_failed().to_owned()),
        Some(Read::Ready(listed)) => {
            let count = listed.count.to_string();
            let result = if listed.has_more {
                words.paseo_native_page_count(&count)
            } else {
                words.paseo_native_agent_count(&count)
            };
            body.child(result.unwrap_or(count))
        }
    }
}

fn counter(
    in_workspace: bool,
    last: Option<&CounterValue>,
    state: Option<&Read<()>>,
    words: Words<'_>,
    tokens: &Tokens,
    cx: &mut Context<'_, Plugins>,
) -> Div {
    let body = div().flex().flex_col().gap(px(S2));
    if !in_workspace {
        return body.child(words.paseo_native_choose_workspace().to_owned());
    }
    let enabled = !matches!(state, Some(Read::Loading));
    let value = last.map_or(0, |counter| counter.value).to_string();
    let label = words.paseo_native_increment(&value).unwrap_or(value);
    let increment = outline_button("paseo-plugin-counter-increment", label, enabled, tokens)
        .when(enabled, |button| {
            button.on_click(cx.listener(|page, _, _, cx| page.run_surface(cx)))
        });
    let text = match state {
        Some(Read::Loading) => Some(words.paseo_native_request_pending()),
        Some(Read::Failed) => Some(words.paseo_native_read_failed()),
        None | Some(Read::Ready(())) => None,
    };
    body.child(div().child(increment))
        .children(text.map(str::to_owned))
        .children(last.map(|counter| counter.handled_by.clone()))
}
