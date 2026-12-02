//! Available observations, including their pending refresh, feed pins; source/account labels cannot define identities.
use super::{Inventory, LimitStatus, SummaryAccount, SummaryWindow, limit_view, window_label};
use crate::{agent_mark::AgentMark, localization::Translator, prefs::UsagePreferences};
use vessel_proto::{
    conversation::FiniteNumber,
    limits::{LimitKey, LimitPeriod},
    usage_reports::{
        BuiltinUsageSource, SavedUsageSource, SourceReportEntry, SourceReportState, UsageReports,
        UsageShortLabel, UsageSourceAvailability, UsageSourceId, UsageSummary,
    },
};
/// One canonical source identity works across the legacy adapter and generic report transport.
#[must_use]
pub fn saved_source(harness: &vessel_proto::HarnessRef) -> Option<UsageSourceId> {
    SavedUsageSource::for_harness(harness).and_then(|source| source.id().ok())
}
/// One reported window as the summary reads it, its standard label in the
/// viewer's language. The source's own short label wins; a standard window
/// it left without one reads "5h"/"wk" as on the saved-login path.
fn report_window(
    window: &vessel_proto::usage_reports::UsageWindow,
    words: &'static Translator,
) -> SummaryWindow<LimitKey> {
    let (id, label) = (window.id.as_str(), window.label.as_str());
    SummaryWindow {
        id: window.id.clone(),
        label: super::window_label_text(id, label, words),
        short_label: window
            .short_label
            .as_ref()
            .map(|short| match short {
                UsageShortLabel::Hidden => String::new(),
                UsageShortLabel::Text(text) => text.as_str().to_owned(),
            })
            .or_else(|| super::window_short_text(id, label, words)),
        summary: window.summary == UsageSummary::Included,
        used: window.used.and_then(|value| FiniteNumber::new(value.get())),
        remaining: window
            .remaining
            .and_then(|value| FiniteNumber::new(value.get())),
    }
}
/// Usage cards and the summary share one order and one visibility filter.
#[must_use]
pub fn visible_source_cards<'a>(
    reports: &'a UsageReports,
    preferences: &UsagePreferences,
) -> Vec<&'a SourceReportEntry> {
    ordered_source_cards(reports, preferences)
        .into_iter()
        .filter(|entry| {
            preferences
                .card_visibility
                .get(entry.id())
                .copied()
                .unwrap_or(true)
        })
        .collect()
}

/// Show available cards in the same order, including locally hidden ones
/// so the Usage options can restore them.
#[must_use]
pub fn ordered_source_cards<'a>(
    reports: &'a UsageReports,
    preferences: &UsagePreferences,
) -> Vec<&'a SourceReportEntry> {
    let mut cards: Vec<_> = reports
        .reports
        .as_slice()
        .iter()
        .filter(|entry| {
            reports
                .sources
                .as_slice()
                .iter()
                .find(|source| &source.id == entry.source())
                .is_none_or(|source| source.availability == UsageSourceAvailability::Enabled)
        })
        .collect();
    cards.sort_by_cached_key(|entry| {
        (
            preferences
                .card_order
                .iter()
                .position(|id| id == entry.id())
                .unwrap_or(usize::MAX),
            entry.source_label.as_str().to_lowercase(),
            entry
                .account_label
                .as_ref()
                .map(|label| label.as_str().to_lowercase()),
            entry.id().clone(),
        )
    });
    cards
}

/// Source defaults and independent explicit used/remaining values remain pure view data.
#[must_use]
pub fn summary_candidates(
    inventory: &Inventory,
    preferences: &UsagePreferences,
    words: &'static Translator,
) -> Vec<SummaryAccount<UsageSourceId, LimitKey>> {
    if let Some(reports) = inventory.source_reports() {
        if reports.policy == vessel_proto::limits::ExternalLookup::Off {
            return Vec::new();
        }
        return visible_source_cards(reports, preferences)
            .into_iter()
            .filter_map(|entry| {
                let observed = match &entry.state {
                    SourceReportState::Available { observed }
                    | SourceReportState::Refreshing {
                        origin: vessel_proto::usage_reports::UsageRefreshOrigin::Available,
                        retained: Some(observed),
                        ..
                    } => observed,
                    SourceReportState::NotRequested
                    | SourceReportState::Refreshing { .. }
                    | SourceReportState::Unavailable { .. }
                    | SourceReportState::Failed { .. } => return None,
                };
                Some(SummaryAccount {
                    source: entry.source().clone(),
                    windows: observed
                        .report
                        .windows
                        .as_slice()
                        .iter()
                        .map(|window| report_window(window, words))
                        .collect(),
                })
            })
            .collect();
    }
    inventory
        .accounts()
        .iter()
        .filter_map(|account| {
            let limits = account.result.as_ref().ok()?;
            let view = limit_view(limits);
            if view.status != LimitStatus::Current {
                return None;
            }
            let snapshot = view.snapshot?;
            Some(SummaryAccount {
                source: saved_source(account.account.harness())?,
                windows: snapshot
                    .windows
                    .iter()
                    .map(|window| SummaryWindow {
                        id: window.id.clone(),
                        label: window_label(window, words),
                        short_label: match window.period {
                            LimitPeriod::FiveHour => {
                                Some(words.usage().short_five_hour().to_owned())
                            }
                            LimitPeriod::Weekly => Some(words.usage().short_weekly().to_owned()),
                            LimitPeriod::Unknown => Some(String::new()),
                            LimitPeriod::Other { .. } => None,
                        },
                        summary: false,
                        used: window.used.and_then(|value| FiniteNumber::new(value.get())),
                        remaining: None,
                    })
                    .collect(),
            })
        })
        .collect()
}
/// The node's typed built-in mark is authoritative; arbitrary source labels/ids never brand a card.
#[must_use]
pub fn source_mark(inventory: &Inventory, source: &UsageSourceId) -> AgentMark {
    if let Some(reports) = inventory.source_reports() {
        let builtin = reports
            .sources
            .as_slice()
            .iter()
            .find(|entry| &entry.id == source)
            .and_then(|entry| entry.builtin)
            .or_else(|| {
                reports
                    .reports
                    .as_slice()
                    .iter()
                    .find(|entry| entry.source() == source)
                    .and_then(|entry| entry.builtin)
            });
        return builtin_source_mark(builtin);
    }
    inventory
        .accounts()
        .iter()
        .find(|account| saved_source(account.account.harness()).as_ref() == Some(source))
        .map_or(AgentMark::Generic, |account| {
            AgentMark::of(account.account.harness())
        })
}

/// Match only the node's typed built-in source. New vendor artwork remains Generic
/// until K/operator approval; labels and source-id spellings never select a brand.
#[must_use]
pub const fn builtin_source_mark(builtin: Option<BuiltinUsageSource>) -> AgentMark {
    match builtin {
        Some(BuiltinUsageSource::Claude) => AgentMark::ClaudeCode,
        Some(BuiltinUsageSource::Codex) => AgentMark::Codex,
        Some(BuiltinUsageSource::Copilot) => AgentMark::Copilot,
        Some(BuiltinUsageSource::OpenCodeGo) => AgentMark::OpenCode,
        Some(
            BuiltinUsageSource::Cursor
            | BuiltinUsageSource::Grok
            | BuiltinUsageSource::Kimi
            | BuiltinUsageSource::MiniMax
            | BuiltinUsageSource::Zai,
        )
        | None => AgentMark::Generic,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::localization::ENGLISH;
    use vessel_proto::{
        limits::{ExternalLookup, LimitPercent},
        usage::CostVisibility,
        usage_reports::{AvailableUsageReport, SuccessfulUsageReport, UsageWindow},
    };
    #[test]
    fn only_existing_typed_artwork_is_selected() {
        for (source, mark) in [
            (BuiltinUsageSource::Claude, AgentMark::ClaudeCode),
            (BuiltinUsageSource::Codex, AgentMark::Codex),
            (BuiltinUsageSource::Copilot, AgentMark::Copilot),
            (BuiltinUsageSource::OpenCodeGo, AgentMark::OpenCode),
            (BuiltinUsageSource::Cursor, AgentMark::Generic),
            (BuiltinUsageSource::Grok, AgentMark::Generic),
            (BuiltinUsageSource::Kimi, AgentMark::Generic),
            (BuiltinUsageSource::MiniMax, AgentMark::Generic),
            (BuiltinUsageSource::Zai, AgentMark::Generic),
        ] {
            assert_eq!(builtin_source_mark(Some(source)), mark);
        }
        assert_eq!(builtin_source_mark(None), AgentMark::Generic);
    }
    fn observed_window() -> SuccessfulUsageReport {
        let report = AvailableUsageReport {
            windows: vec![UsageWindow {
                id: "week".parse().unwrap(),
                label: "Weekly".parse().unwrap(),
                short_label: Some(UsageShortLabel::Hidden),
                summary: UsageSummary::Included,
                used: Some(LimitPercent::reported(FiniteNumber::new(30.0).unwrap())),
                remaining: Some(LimitPercent::reported(FiniteNumber::new(65.0).unwrap())),
                resets_at: None,
                runs_out_at: None,
                shortfall: None,
                tone: None,
            }]
            .try_into()
            .unwrap(),
            ..Default::default()
        };
        SuccessfulUsageReport {
            at: chrono::DateTime::UNIX_EPOCH,
            report,
        }
    }
    #[test]
    fn equal_labels_do_not_merge_accounts_and_retained_failures_never_enter_summary() {
        let observed = observed_window();
        let mut entries = Vec::new();
        for account in ["first", "second"] {
            entries.push(SourceReportEntry::new(
                format!("copilot:{account}").parse().unwrap(),
                "Same label".parse().unwrap(),
                Some(BuiltinUsageSource::Copilot),
                None,
                Some("Same account label".parse().unwrap()),
                SourceReportState::Available {
                    observed: observed.clone(),
                },
            ));
        }
        for (account, origin) in [
            (
                "pending-current",
                vessel_proto::usage_reports::UsageRefreshOrigin::Available,
            ),
            (
                "pending-failed",
                vessel_proto::usage_reports::UsageRefreshOrigin::Unavailable,
            ),
        ] {
            entries.push(SourceReportEntry::new(
                format!("copilot:{account}").parse().unwrap(),
                "Same label".parse().unwrap(),
                Some(BuiltinUsageSource::Copilot),
                None,
                None,
                SourceReportState::Refreshing {
                    origin,
                    started_at: None,
                    retained: Some(observed.clone()),
                },
            ));
        }
        entries.push(SourceReportEntry::new(
            "copilot:failed".parse().unwrap(),
            "Same label".parse().unwrap(),
            Some(BuiltinUsageSource::Copilot),
            None,
            None,
            SourceReportState::Failed {
                attempted_at: None,
                reason: vessel_proto::usage_reports::UsageFetchFailure::Unreachable,
                retry_at: None,
                retained: Some(observed),
                logins: vessel_proto::usage_reports::ReportLoginFailures::default(),
            },
        ));
        let mut reports = UsageReports {
            at: chrono::DateTime::UNIX_EPOCH,
            policy: ExternalLookup::On,
            cost_visibility: CostVisibility::Permitted,
            sources: vessel_proto::usage_reports::ReportSourceDescriptors::default(),
            reports: entries.try_into().unwrap(),
            source_failures: vessel_proto::usage_reports::ReportSourceFailures::default(),
        };
        let words = Translator::get(ENGLISH).unwrap();
        let inventory = Inventory::Sources {
            reports: reports.clone(),
            refresh_problem: None,
        };
        let candidates = summary_candidates(&inventory, &UsagePreferences::default(), words);
        assert_eq!(candidates.len(), 3);
        let pinned = super::super::pinned_windows(
            &candidates,
            &super::super::PinSelection::default(),
            super::super::DisplayAs::Remaining,
        );
        assert_eq!(pinned.len(), 3);
        assert_eq!(pinned[0].percent.text(), "65%");
        assert_ne!(pinned[0].group, pinned[1].group);
        reports.policy = ExternalLookup::Off;
        assert!(
            summary_candidates(
                &Inventory::Sources {
                    reports,
                    refresh_problem: None
                },
                &UsagePreferences::default(),
                words
            )
            .is_empty()
        );
    }
    #[test]
    fn saved_card_visibility_and_order_are_shared_by_usage_and_sidebar() {
        let entries: Vec<_> = ["alpha", "beta", "gamma"]
            .into_iter()
            .map(|source| {
                SourceReportEntry::new(
                    format!("{source}:fixture").parse().unwrap(),
                    source.parse().unwrap(),
                    None,
                    None,
                    None,
                    SourceReportState::Available {
                        observed: observed_window(),
                    },
                )
            })
            .collect();
        let reports = UsageReports {
            at: chrono::DateTime::UNIX_EPOCH,
            policy: ExternalLookup::On,
            cost_visibility: CostVisibility::Permitted,
            sources: vessel_proto::usage_reports::ReportSourceDescriptors::default(),
            reports: entries.try_into().unwrap(),
            source_failures: vessel_proto::usage_reports::ReportSourceFailures::default(),
        };
        let prefs: UsagePreferences = serde_json::from_value(serde_json::json!({
            "cardOrder": ["gamma:fixture"],
            "cardsOff": ["beta:fixture"]
        }))
        .unwrap();
        let reopened: UsagePreferences =
            serde_json::from_str(&serde_json::to_string(&prefs).unwrap()).unwrap();
        assert_eq!(reopened, prefs);
        let cards = visible_source_cards(&reports, &reopened)
            .into_iter()
            .map(|card| card.source().as_str())
            .collect::<Vec<_>>();
        assert_eq!(cards, ["gamma", "alpha"]);
        let inventory = Inventory::Sources {
            reports,
            refresh_problem: None,
        };
        let summary = summary_candidates(&inventory, &reopened, Translator::get(ENGLISH).unwrap());
        assert_eq!(
            summary
                .iter()
                .map(|card| card.source.as_str())
                .collect::<Vec<_>>(),
            ["gamma", "alpha"]
        );
    }
}
