//! Native plugin gallery and installed detail. All remote text is inert.

mod editor;

use gpui::{
    Context, Div, ElementId, ParentElement as _, Stateful, StatefulInteractiveElement as _,
    Styled as _, Window, div, px,
};
use vessel_app_kit::theme::spacing::{S1, S2, S3};
use vessel_app_kit::{Tokens, Type, TypeExt as _, outline_button, settings};
use vessel_app_link::paseo::plugins::{
    ClientContribution, Enablement, NativeContribution, PluginId, display_settings,
    marketplace::{InstallSource, Listing, ListingDetail, ListingId},
};
use vessel_app_view::{localization::Plugins as Words, plugins::status_word};
use vessel_proto::plugins::PluginStatus;

use super::super::surfaces;
use super::{Action, Consent, Feedback, Plugins, Read, View};

pub(in super::super) fn render(
    page: &Plugins,
    words: Words<'_>,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, Plugins>,
) -> Div {
    let Some(view) = &page.market.view else {
        return div();
    };
    let busy = page.market.busy();
    let frame = column().child(div().child(action(
        "paseo-market-back",
        words.paseo_back(),
        !busy,
        tokens,
        cx,
        |page, _, cx| page.close_market(cx),
    )));
    let body = match view {
        View::Browse(listings) => browse(page, listings.as_deref(), words, tokens, cx),
        View::Listing(id, detail) => listing(page, id, detail.as_ref(), words, tokens, cx),
        View::Directory => directory(page, words, tokens, compact, cx),
        View::Installed { id, status, host } => {
            installed(page, id, *status, *host, words, tokens, cx)
        }
        View::Display { id, draft, .. } => {
            editor::editor(page, id, draft.as_ref(), words, tokens, compact, cx)
        }
    };
    frame
        .children(
            page.market
                .notice(words)
                .map(|message| text(message, tokens)),
        )
        .children(busy.then(|| text(words.paseo_market_pending(), tokens)))
        .child(body)
        .children(page.market.consent.as_ref().map(|consent| {
            confirmation(
                consent,
                page.market_host_name().as_deref(),
                words,
                tokens,
                cx,
            )
        }))
}

fn browse(
    page: &Plugins,
    listings: Option<&[Listing]>,
    words: Words<'_>,
    tokens: &Tokens,
    cx: &mut Context<'_, Plugins>,
) -> Div {
    let enabled = !page.market.busy();
    let controls = buttons()
        .child(action(
            "paseo-market-directory",
            words.paseo_market_directory(),
            enabled,
            tokens,
            cx,
            Plugins::show_market_directory,
        ))
        .child(action(
            "paseo-market-refresh",
            words.logs_refresh(),
            enabled,
            tokens,
            cx,
            |page, _, cx| page.open_market(cx),
        ));
    let mut body = column()
        .child(heading(words.paseo_market_gallery(), tokens))
        .child(controls);
    if let Some(listings) = listings {
        if listings.is_empty() {
            body = body.child(text(words.paseo_market_empty(), tokens));
        }
        body = body.child(settings::card(tokens).children(listings.iter().map(|row| {
            let id = row.id.clone();
            let name = row.name.clone();
            column()
                .p(px(S2))
                .child(div().child(action(
                    format!("paseo-market-listing-{}", id.as_str()),
                    &name,
                    enabled,
                    tokens,
                    cx,
                    move |page, _, cx| page.show_listing(id.clone(), cx),
                )))
                .child(text(&row.description, tokens))
        })));
    }
    body
}

fn listing(
    page: &Plugins,
    id: &ListingId,
    detail: Option<&ListingDetail>,
    words: Words<'_>,
    tokens: &Tokens,
    cx: &mut Context<'_, Plugins>,
) -> Div {
    let enabled = !page.market.busy();
    let mut body = column().child(div().child(action(
        "paseo-market-return-gallery",
        words.paseo_market_gallery(),
        enabled,
        tokens,
        cx,
        |page, _, cx| page.open_market(cx),
    )));
    let Some(detail) = detail else {
        let id = id.clone();
        return body.child(div().child(action(
            "paseo-market-listing-retry",
            words.retry(),
            enabled,
            tokens,
            cx,
            move |page, _, cx| page.show_listing(id.clone(), cx),
        )));
    };
    let listing = &detail.listing;
    body = body
        .child(heading(&listing.name, tokens))
        .child(text(listing.id.as_str(), tokens));
    body = body
        .child(text(
            listing
                .author
                .name
                .as_deref()
                .unwrap_or(&listing.author.github),
            tokens,
        ))
        .child(text(
            &format!("{} {}", words.paseo_market_reviewed(), listing.reviewed_at),
            tokens,
        ))
        .child(text(&listing.description, tokens))
        .child(text(&detail.readme, tokens));
    body.child(div().child(listing_action(page, &listing.id, words, tokens, cx)))
}

fn listing_action(
    page: &Plugins,
    listing_id: &ListingId,
    words: Words<'_>,
    tokens: &Tokens,
    cx: &mut Context<'_, Plugins>,
) -> Stateful<Div> {
    let enabled = !page.market.busy();
    let installed = match &page.inventory {
        Read::Ready(inventory) => inventory
            .plugins
            .iter()
            .find(|plugin| plugin.listing.as_ref() == Some(listing_id))
            .map(|plugin| plugin.id.clone()),
        Read::Loading | Read::Failed => None,
    };
    if let Some(installed) = installed {
        action(
            "paseo-market-open-installed",
            words.paseo_market_open(),
            enabled,
            tokens,
            cx,
            move |page, _, cx| page.open_installation(installed.clone(), cx),
        )
    } else {
        let id = listing_id.clone();
        let supported = page
            .market_features()
            .is_some_and(|features| features.plugin_source_installation);
        action(
            "paseo-market-request-install",
            words.install(),
            enabled && supported,
            tokens,
            cx,
            move |page, _, cx| {
                page.market.consent = Some(Consent::Install(InstallSource::Registry(id.clone())));
                cx.notify();
            },
        )
    }
}

fn directory(
    page: &Plugins,
    words: Words<'_>,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, Plugins>,
) -> Div {
    let enabled = !page.market.busy();
    column()
        .child(heading(words.paseo_market_directory(), tokens))
        .child(text(words.paseo_market_path(), tokens))
        .children(enabled.then(|| page.market.directory.element(tokens, compact, cx)))
        .child(div().child(action(
            "paseo-market-inspect",
            words.paseo_market_inspect(),
            enabled,
            tokens,
            cx,
            |page, _, cx| {
                let input = page.market.directory.text(cx);
                page.inspect_market_path(&input, cx);
            },
        )))
}

fn installed(
    page: &Plugins,
    id: &PluginId,
    receipt: Option<PluginStatus>,
    host: Option<Enablement>,
    words: Words<'_>,
    tokens: &Tokens,
    cx: &mut Context<'_, Plugins>,
) -> Div {
    let plugin = page.inventory_plugin(id);
    let enabled = !page.market.busy();
    let name = plugin
        .and_then(|item| item.name.as_deref())
        .unwrap_or_else(|| id.as_str());
    let mut body = column()
        .child(heading(name, tokens))
        .child(text(id.as_str(), tokens));
    if let Some(status) = plugin.map(|item| item.status).or(receipt) {
        body = body.child(text(status_word(words, status), tokens));
    }
    if let Some(description) = plugin.and_then(|item| item.description.as_deref()) {
        body = body.child(text(description, tokens));
    }
    if let Some(error) = plugin.and_then(|item| item.failure.as_deref()) {
        body = body.child(text(error, tokens));
    }
    if host == Some(Enablement::Disabled) {
        body = body
            .child(text(words.paseo_market_host_off(), tokens))
            .child(div().child(action(
                "paseo-market-host-enable",
                words.global_title(),
                enabled,
                tokens,
                cx,
                |page, _, cx| {
                    page.market.consent = Some(Consent::EnableHost);
                    cx.notify();
                },
            )));
    }
    if plugin.is_some_and(|item| item.contribution == Some(ClientContribution::Published)) {
        let known = plugin.and_then(NativeContribution::for_plugin).is_some()
            || plugin.is_some_and(display_settings::supports);
        if !known {
            body = body.child(text(words.paseo_market_electron(), tokens));
        }
    }
    body.child(installation_actions(page, id, words, tokens, cx))
}

fn installation_actions(
    page: &Plugins,
    id: &PluginId,
    words: Words<'_>,
    tokens: &Tokens,
    cx: &mut Context<'_, Plugins>,
) -> Div {
    let plugin = page.inventory_plugin(id);
    let enabled = !page.market.busy();
    let target = id.clone();
    let mut actions = buttons()
        .child(action(
            "paseo-market-installed-refresh",
            words.logs_refresh(),
            enabled,
            tokens,
            cx,
            |page, _, cx| {
                page.refresh(cx);
                page.run_market(Action::ReadHost, cx);
            },
        ))
        .child(action(
            "paseo-market-installed-logs",
            words.logs(),
            enabled,
            tokens,
            cx,
            move |page, _, cx| {
                page.market.clear();
                page.show_logs(target.clone(), cx);
            },
        ));
    if plugin.is_some_and(|item| {
        item.enablement == Some(Enablement::Enabled) && item.status != PluginStatus::Disabled
    }) {
        let id = id.clone();
        actions = actions.child(action(
            "paseo-market-reload",
            words.reload(),
            enabled,
            tokens,
            cx,
            move |page, _, cx| page.run_market(Action::Reload(id.clone()), cx),
        ));
    }
    if let Some(route) = plugin.and_then(NativeContribution::for_plugin) {
        let id = id.clone();
        actions = actions.child(action(
            "paseo-market-open-surface",
            surfaces::label(route, words),
            enabled,
            tokens,
            cx,
            move |page, _, cx| {
                page.market.clear();
                page.open_surface(id.clone(), route, cx);
            },
        ));
    }
    if plugin.is_some_and(display_settings::supports)
        && page
            .market_features()
            .is_some_and(|features| features.plugin_settings)
    {
        let id = id.clone();
        actions = actions.child(action(
            "paseo-market-display-settings",
            words.paseo_market_display(),
            enabled,
            tokens,
            cx,
            move |page, _, cx| page.show_display_settings(id.clone(), cx),
        ));
    }
    actions
}

fn confirmation(
    consent: &Consent,
    host: Option<&str>,
    words: Words<'_>,
    tokens: &Tokens,
    cx: &mut Context<'_, Plugins>,
) -> Div {
    let (summary, source, label) = match consent {
        Consent::Install(InstallSource::Registry(id)) => (
            words.trusted_description(),
            Some(id.as_str()),
            words.paseo_market_confirm_install(),
        ),
        Consent::Install(InstallSource::Directory(path, _)) => (
            words.trusted_description(),
            Some(path.as_str()),
            words.paseo_market_confirm_install(),
        ),
        Consent::EnableHost => (
            words.paseo_market_host_trust(),
            None,
            words.paseo_market_confirm_host(),
        ),
    };
    settings::card(tokens).child(
        column()
            .p(px(S3))
            .child(heading(words.trusted_title(), tokens))
            .children(host.map(|label| text(label, tokens)))
            .child(text(summary, tokens))
            .children(source.map(|source| text(source, tokens)))
            .children(match consent {
                Consent::Install(InstallSource::Directory(_, plugin)) => {
                    Some(text(plugin.as_str(), tokens))
                }
                Consent::Install(InstallSource::Registry(_)) | Consent::EnableHost => None,
            })
            .child(
                buttons()
                    .child(action(
                        "paseo-market-confirm",
                        label,
                        true,
                        tokens,
                        cx,
                        |page, _, cx| page.confirm_market(cx),
                    ))
                    .child(action(
                        "paseo-market-cancel",
                        words.cancel(),
                        true,
                        tokens,
                        cx,
                        |page, _, cx| {
                            page.market.consent = None;
                            cx.notify();
                        },
                    )),
            ),
    )
}

impl Feedback {
    pub(super) fn words(self, words: Words<'_>) -> &str {
        match self {
            Self::Permission => words.paseo_market_permission(),
            Self::Refused => words.paseo_change_refused(),
            Self::Uncertain => words.paseo_market_uncertain(),
            Self::Unavailable => words.paseo_market_unavailable(),
            Self::InvalidSource => words.paseo_market_absolute_path(),
            Self::InvalidSettings => words.paseo_market_invalid_display(),
            Self::Conflict => words.paseo_market_conflict(),
            Self::ReadFailed => words.paseo_market_failed(),
            Self::Installed => words.paseo_market_installed(),
            Self::Activated => words.paseo_market_activated(),
            Self::Reloaded(PluginStatus::Running) => words.paseo_market_reloaded(),
            Self::Reloaded(PluginStatus::Disabled | PluginStatus::Failed) => {
                words.paseo_market_reload_failed()
            }
            Self::Saved => words.paseo_market_saved(),
        }
    }
}

fn action(
    id: impl Into<ElementId>,
    label: &str,
    enabled: bool,
    tokens: &Tokens,
    cx: &mut Context<'_, Plugins>,
    handler: impl Fn(&mut Plugins, &mut Window, &mut Context<'_, Plugins>) + 'static,
) -> Stateful<Div> {
    let button = outline_button(id, label.to_owned(), enabled, tokens);
    if enabled {
        button.on_click(cx.listener(move |page, _, window, cx| handler(page, window, cx)))
    } else {
        button
    }
}
fn heading(title: &str, tokens: &Tokens) -> Div {
    div()
        .type_(Type::Title)
        .text_color(tokens.neutral.foreground)
        .child(title.to_owned())
}
fn text(value: &str, tokens: &Tokens) -> Div {
    div()
        .type_(Type::Body)
        .text_color(tokens.neutral.foreground_muted)
        .child(value.to_owned())
}
fn column() -> Div {
    div().flex().flex_col().gap(px(S3))
}
fn buttons() -> Div {
    div().flex().flex_wrap().gap(px(S1))
}
