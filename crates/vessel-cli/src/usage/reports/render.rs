//! Keep independently measured windows and retained observations distinct in
//! CLI output. An absent provider value never becomes zero or a derived quota.
use std::fmt::{self, Write as _};

use vessel_proto::usage_reports::{
    NoQuotaReason, SourceReportEntry, SourceReportState, SuccessfulUsageReport,
    UsageAttemptFailure, UsageBalance, UsageBalanceUnit, UsageCompleteness, UsageFetchFailure,
    UsageProblem, UsageWindow,
};

use super::super::limits_render;

pub(super) fn entry(text: &mut String, entry: &SourceReportEntry) -> fmt::Result {
    write!(text, "{} ", entry.source_label.as_str())?;
    if let Some(account) = &entry.account_label {
        write!(text, "/ {} ", account.as_str())?;
    }
    writeln!(text, "({})", entry.id())?;
    let retained = match &entry.state {
        SourceReportState::NotRequested => {
            return writeln!(text, "  No observation yet. Request --refresh to check.");
        }
        SourceReportState::Refreshing { retained, .. } => {
            writeln!(text, "  Refresh in progress.")?;
            retained
        }
        SourceReportState::Available { observed } => return observation(text, observed),
        SourceReportState::Unavailable {
            problem, retained, ..
        } => {
            writeln!(text, "  {}", unavailable(problem))?;
            retained
        }
        SourceReportState::Failed {
            reason, retained, ..
        } => {
            writeln!(text, "  {}", fetch_failure(*reason))?;
            retained
        }
    };
    if let Some(observed) = retained {
        writeln!(text, "  Previous successful observation:")?;
        observation(text, observed)?;
    }
    Ok(())
}

fn observation(text: &mut String, observed: &SuccessfulUsageReport) -> fmt::Result {
    let values = &observed.report;
    writeln!(
        text,
        "  Observed {}",
        observed.at.format("%Y-%m-%d %H:%M UTC")
    )?;
    if let Some(plan) = &values.plan {
        writeln!(text, "  Plan: {}", plan.as_str())?;
    }
    if values.completeness == UsageCompleteness::Partial {
        writeln!(text, "  The source reported incomplete data.")?;
    }
    for window in values.windows.as_slice() {
        write_window(text, window)?;
    }
    for balance in values.balances.as_slice() {
        write_balance(text, balance)?;
    }
    for detail in values.details.as_slice() {
        writeln!(
            text,
            "  {}: {}",
            detail.label.as_str(),
            detail.value.as_str()
        )?;
    }
    Ok(())
}

fn write_window(text: &mut String, window: &UsageWindow) -> fmt::Result {
    write!(text, "  {}:", window.label.as_str())?;
    if let Some(used) = window.used {
        write!(text, " {}% used.", used.get())?;
    }
    if let Some(remaining) = window.remaining {
        write!(text, " {}% remaining.", remaining.get())?;
    }
    if window.used.is_none() && window.remaining.is_none() {
        text.push_str(" No percentage reported.");
    }
    if let Some(reset) = window.resets_at {
        write!(text, " Resets {}.", reset.format("%Y-%m-%d %H:%M UTC"))?;
    }
    if let Some(runs_out) = window.runs_out_at {
        write!(
            text,
            " Forecast to run out {}.",
            runs_out.format("%Y-%m-%d %H:%M UTC")
        )?;
    }
    if let Some(shortfall) = window.shortfall {
        write!(text, " Forecast shortfall {}%.", shortfall.get())?;
    }
    writeln!(text)
}

fn write_balance(text: &mut String, balance: &UsageBalance) -> fmt::Result {
    let unit = match balance.unit {
        UsageBalanceUnit::Usd => "USD",
        UsageBalanceUnit::Credits => "credits",
        UsageBalanceUnit::Requests => "requests",
        UsageBalanceUnit::Tokens => "tokens",
    };
    write!(text, "  {}:", balance.label.as_str())?;
    for (label, amount) in [
        ("used", balance.used),
        ("remaining", balance.remaining),
        ("limit", balance.limit),
    ] {
        if let Some(value) = amount {
            write!(text, " {label} {} {unit}.", value.get())?;
        }
    }
    if balance.used.is_none() && balance.remaining.is_none() && balance.limit.is_none() {
        text.push_str(" No amount available.");
    }
    if let Some(reset) = balance.resets_at {
        write!(text, " Resets {}.", reset.format("%Y-%m-%d %H:%M UTC"))?;
    }
    writeln!(text)
}

pub(super) fn failure(failure: &UsageAttemptFailure) -> &'static str {
    match failure {
        UsageAttemptFailure::Unavailable { problem } => unavailable(problem),
        UsageAttemptFailure::Error { reason } => fetch_failure(*reason),
    }
}

fn unavailable(problem: &UsageProblem) -> &'static str {
    match problem {
        UsageProblem::Login { reason } => limits_render::failure(*reason),
        UsageProblem::NoQuota { reason } => match reason {
            NoQuotaReason::NoActivePlan => "No active coding subscription.",
            NoQuotaReason::NoAllowance => "This account has no reported allowance.",
            NoQuotaReason::Inactive => "This subscription is inactive.",
        },
    }
}

fn fetch_failure(reason: UsageFetchFailure) -> &'static str {
    match reason {
        UsageFetchFailure::TimedOut => "The source did not respond in time.",
        UsageFetchFailure::Unreachable => "The source could not be reached.",
        UsageFetchFailure::ChangedResponse => "The source returned an unsupported report.",
        UsageFetchFailure::SourceRemoved => "The source is no longer available.",
        UsageFetchFailure::Busy => "The source is busy. Try again.",
        UsageFetchFailure::HelperUnavailable => "The source helper is unavailable.",
    }
}
