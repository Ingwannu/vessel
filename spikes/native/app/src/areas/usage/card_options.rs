//! Locally hide or prioritize an exact report in both Usage and the sidebar.

use vessel_app_kit::ui::{
    Context, Div, FluentBuilder as _, IntoElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, div, px,
};
use vessel_app_kit::{Tokens, outline_button, settings};
use vessel_app_view::prefs::PreferenceChange;
use vessel_app_view::usage::{Inventory, ordered_source_cards};
use vessel_proto::usage_reports::{MAX_USAGE_REPORTS, UsageReportId};

use super::options::{Opening, admitted};
use crate::shell::Shell;

fn current_cards(shell: &Shell) -> Option<Vec<&vessel_proto::usage_reports::SourceReportEntry>> {
    let reports = shell
        .areas
        .usage
        .inventory
        .phase()
        .observation()
        .and_then(Inventory::source_reports)?;
    Some(ordered_source_cards(reports, &shell.prefs.settings.usage))
}

pub(super) fn rows(
    shell: &Shell,
    tokens: &Tokens,
    compact: bool,
    opening: &Opening,
    cx: &mut Context<'_, Shell>,
) -> Option<Div> {
    let words = shell.words.usage();
    let prefs = &shell.prefs.settings.usage;
    let mut rows = div();
    for (index, card) in current_cards(shell)?.into_iter().enumerate() {
        let id = card.id();
        let shown = prefs.card_visibility.get(id).copied().unwrap_or(true);
        let can_hide = prefs.card_visibility.len() < MAX_USAGE_REPORTS
            || prefs.card_visibility.contains_key(id);
        let can_move = index != 0
            && (prefs.card_order.len() < MAX_USAGE_REPORTS || prefs.card_order.contains(id));
        let label = card.account_label.as_ref().map_or_else(
            || card.source_label.as_str().to_owned(),
            |account| format!("{} · {account}", card.source_label),
        );
        let show = settings::switch(
            vessel_app_kit::ui::SharedString::from(format!("usage-card-show-{id}")),
            shown,
            can_hide,
            compact,
            0,
            tokens,
        )
        .when(can_hide, |button| {
            let id = id.clone();
            let opening = opening.clone();
            button.on_click(cx.listener(move |shell, _, window, cx| {
                if can_edit(shell, &opening, &id) {
                    let visible = !shell
                        .prefs
                        .settings
                        .usage
                        .card_visibility
                        .get(&id)
                        .copied()
                        .unwrap_or(true);
                    shell.prefer(
                        &PreferenceChange::UsageCardVisibility {
                            id: id.clone(),
                            visible,
                        },
                        window,
                        cx,
                    );
                }
            }))
        });
        let first = outline_button(
            vessel_app_kit::ui::SharedString::from(format!("usage-card-first-{id}")),
            words.move_card_first(),
            can_move,
            tokens,
        )
        .when(can_move, |button| {
            let id = id.clone();
            let opening = opening.clone();
            button.on_click(cx.listener(move |shell, _, window, cx| {
                if can_edit(shell, &opening, &id) {
                    shell.prefer(&PreferenceChange::UsageCardFirst(id.clone()), window, cx);
                }
            }))
        });
        rows = rows.child(settings::row_at(
            label,
            None,
            None,
            Some(
                div()
                    .flex()
                    .items_center()
                    .gap(px(vessel_app_kit::theme::spacing::S2))
                    .child(show)
                    .child(first)
                    .into_any_element(),
            ),
            false,
            compact,
            tokens,
        ));
    }
    Some(rows)
}

fn can_edit(shell: &Shell, opening: &Opening, id: &UsageReportId) -> bool {
    admitted(shell, opening)
        && current_cards(shell).is_some_and(|cards| cards.iter().any(|card| card.id() == id))
}
