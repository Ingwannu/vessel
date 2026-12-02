//! Display the daemon's quota facts and retained measurements with the
//! shared kit. Unknown amounts stay unknown and quota math stays in view.

use gpui::{Div, ParentElement as _, Styled as _, div, px};
use vessel_app_kit::{
    Tokens, Type, TypeExt, settings,
    theme::spacing,
    usage_meter::{self, Appearance, Share, Tone},
};
use vessel_app_link::paseo::notices::{
    Balance, BalanceUnit, QuotaTone, QuotaWindow, ReportState, UsageObservation, UsageReport,
};
use vessel_app_view::{
    localization::Translator,
    usage::{DisplayAs, DisplayPercent, timestamp},
};
use vessel_proto::conversation::FiniteNumber;

pub(super) fn account_title(report: &UsageReport) -> String {
    report.account_label().map_or_else(
        || report.source_label.clone(),
        |account| format!("{} · {account}", report.source_label),
    )
}

pub(super) fn render(report: &UsageReport, words: &'static Translator, tokens: &Tokens) -> Div {
    let labels = words.paseo_notices();
    let usage = words.usage();
    let offset = *chrono::Local::now().offset();
    let mut card = settings::card(tokens);
    if let Some(at) = report.fetched_at {
        card = card.child(settings::row(
            usage.observed(),
            Some(timestamp(at, offset, words).into()),
            None,
            true,
            tokens,
        ));
    }
    match &report.report {
        ReportState::Available(quota) => {
            card = card.child(measurements(quota, words, offset, tokens));
        }
        ReportState::Unavailable | ReportState::Error => {
            let status = if matches!(report.report, ReportState::Unavailable) {
                labels.account_unavailable()
            } else {
                labels.account_failed()
            };
            card = card.child(settings::row(
                status,
                None,
                None,
                report.fetched_at.is_none(),
                tokens,
            ));
            if let Some(previous) = &report.last_successful {
                card = card
                    .child(settings::row(
                        usage.retained(),
                        previous
                            .fetched_at
                            .map(|at| timestamp(at, offset, words).into()),
                        None,
                        false,
                        tokens,
                    ))
                    .child(measurements(&previous.report, words, offset, tokens));
            }
        }
    }
    settings::section(account_title(report), card, tokens)
}

fn measurements(
    quota: &UsageObservation,
    words: &'static Translator,
    offset: chrono::FixedOffset,
    tokens: &Tokens,
) -> Div {
    let measurements = div()
        .flex()
        .flex_col()
        .gap(px(spacing::S3))
        .p(px(spacing::S4))
        .children(
            quota
                .plan_label
                .as_ref()
                .map(|plan| div().type_(Type::Label).child(plan.clone())),
        )
        .children(
            quota
                .windows
                .iter()
                .map(|window| quota_window(window, words, offset, tokens)),
        )
        .children(
            quota
                .balances
                .iter()
                .map(|balance| balance_row(balance, words, tokens)),
        )
        .children(quota.details.iter().map(|detail| {
            div().type_(Type::Meta).child(detail.label.clone()).child(
                div()
                    .text_color(tokens.text_secondary)
                    .child(detail.value.clone()),
            )
        }));
    if quota.windows.is_empty() && quota.balances.is_empty() && quota.details.is_empty() {
        measurements.child(
            div()
                .text_color(tokens.text_secondary)
                .child(words.usage().none()),
        )
    } else {
        measurements
    }
}

fn quota_window(
    window: &QuotaWindow,
    words: &'static Translator,
    offset: chrono::FixedOffset,
    tokens: &Tokens,
) -> Div {
    let texts = words.usage();
    let used = DisplayPercent::from_reported(
        window.used_pct.and_then(FiniteNumber::new),
        window.remaining_pct.and_then(FiniteNumber::new),
        DisplayAs::Used,
    );
    let used_text = used.map(|percent| {
        let value = percent.text();
        texts.value_used(&value).unwrap_or(value)
    });
    let reset = window
        .resets_at
        .and_then(|at| texts.reset_at(&timestamp(at, offset, words)).ok());
    let forecast = window
        .runs_out_at
        .and_then(|at| texts.runs_out_at(&timestamp(at, offset, words)).ok());
    div()
        .flex()
        .flex_col()
        .gap(px(spacing::S2))
        .child(div().type_(Type::Label).child(window.label.clone()))
        .children(used_text.map(|text| div().child(text)))
        .children(used.map(|percent| {
            usage_meter::bar(
                Share::percent(percent.whole()),
                Appearance::Normal(tone(window.tone)),
                tokens,
            )
        }))
        .children(reset.map(|text| {
            div()
                .type_(Type::Meta)
                .text_color(tokens.text_secondary)
                .child(text)
        }))
        .children(forecast.map(|text| {
            div()
                .type_(Type::Meta)
                .text_color(tokens.danger)
                .child(text)
        }))
}

const fn tone(tone: Option<QuotaTone>) -> Tone {
    match tone {
        None | Some(QuotaTone::Default) => Tone::Default,
        Some(QuotaTone::Ok) => Tone::Ok,
        Some(QuotaTone::Warning) => Tone::Warning,
        Some(QuotaTone::Danger) => Tone::Danger,
    }
}

fn balance_row(balance: &Balance, words: &'static Translator, tokens: &Tokens) -> Div {
    let labels = words.paseo_notices();
    let unit = match balance.unit {
        BalanceUnit::Usd => labels.usd(),
        BalanceUnit::Credits => labels.credits(),
        BalanceUnit::Requests => labels.requests(),
        BalanceUnit::Tokens => labels.tokens(),
    };
    let values = [
        balance
            .used
            .and_then(|value| labels.balance_used(&format!("{value} {unit}")).ok()),
        balance
            .remaining
            .and_then(|value| labels.balance_remaining(&format!("{value} {unit}")).ok()),
        balance
            .limit
            .and_then(|value| labels.balance_limit(&format!("{value} {unit}")).ok()),
    ]
    .into_iter()
    .flatten();
    div().type_(Type::Meta).child(balance.label.clone()).child(
        div()
            .flex()
            .flex_wrap()
            .gap(px(spacing::S2))
            .text_color(tokens.text_secondary)
            .children(values.map(|fact| div().child(fact))),
    )
}
