//! The audited display-settings form for the pinned example's host document.

use gpui::{Context, Div, ParentElement as _, div};
use vessel_app_kit::Tokens;
use vessel_app_link::paseo::plugins::{
    PluginId,
    display_settings::{GroupBy, Values},
};
use vessel_app_view::localization::Plugins as Words;

use super::{Plugins, action, buttons, column, heading, text};

pub(super) fn editor(
    page: &Plugins,
    id: &PluginId,
    draft: Option<&Values>,
    words: Words<'_>,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, Plugins>,
) -> Div {
    let enabled = !page.market.busy();
    let id = id.clone();
    let mut body = column()
        .child(heading(words.paseo_market_display(), tokens))
        .child(div().child(action(
            "paseo-market-display-refresh",
            words.document_reload(),
            enabled,
            tokens,
            cx,
            move |page, _, cx| page.show_display_settings(id.clone(), cx),
        )));
    if let Some(values) = draft {
        body = body.child(text(words.paseo_market_display_title(), tokens));
        if enabled {
            body = body.child(page.market.title.element(tokens, compact, cx));
        }
        let choices = [
            (GroupBy::Project, words.paseo_native_projects()),
            (GroupBy::Workspace, words.paseo_native_workspaces()),
            (GroupBy::None, words.paseo_market_group_none()),
        ];
        body = body
            .child(text(words.paseo_market_group(), tokens))
            .child(
                buttons().children(choices.into_iter().map(|(group, label)| {
                    let key = match group {
                        GroupBy::Project => "project",
                        GroupBy::Workspace => "workspace",
                        GroupBy::None => "none",
                    };
                    let label = if group == values.group_by {
                        format!("✓ {label}")
                    } else {
                        label.to_owned()
                    };
                    action(
                        format!("paseo-market-display-{key}"),
                        &label,
                        enabled,
                        tokens,
                        cx,
                        move |page, _, cx| page.set_market_group(group, cx),
                    )
                })),
            )
            .child(
                buttons()
                    .child(action(
                        "paseo-market-display-metadata",
                        if values.show_metadata {
                            words.paseo_market_hide_metadata()
                        } else {
                            words.paseo_market_show_metadata()
                        },
                        enabled,
                        tokens,
                        cx,
                        |page, _, cx| page.toggle_market_metadata(cx),
                    ))
                    .child(action(
                        "paseo-market-display-save",
                        words.paseo_market_save(),
                        page.market.can_save_settings(),
                        tokens,
                        cx,
                        |page, _, cx| {
                            let title = page.market.title.text(cx);
                            page.save_market_settings(title, cx);
                        },
                    )),
            );
    }
    body
}
