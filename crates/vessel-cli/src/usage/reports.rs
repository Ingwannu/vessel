//! Account reports share the node's typed discovery, refresh budget and
//! permission projection. Ledger totals and legacy profile limits keep their
//! own commands because neither can establish an exact report identity.
use std::fmt::Write as _;

use vessel_client::NodeClient;
use vessel_proto::{
    limits::{ExternalLookup, LimitRefresh},
    usage::CostVisibility,
    usage_reports::{
        ACCOUNT_REPORTS_PROTOCOL, InspectUsageReport, ListUsageReports, UsageReportId,
        UsageReportLookup, UsageReportScope, UsageReports,
    },
};

use crate::{
    args::{UsageReportCommand, parity::Presentation},
    error::CliError,
    io,
    parity::output,
    selector::SessionSelector,
};

mod render;

pub(super) async fn run(
    client: &NodeClient,
    command: UsageReportCommand,
    presentation: Presentation,
) -> Result<(), CliError> {
    match command {
        UsageReportCommand::List { session, refresh } => {
            list(client, session, refresh, presentation).await
        }
        UsageReportCommand::Inspect { id, refresh } => {
            inspect(client, id, refresh, presentation).await
        }
    }
}

async fn list(
    client: &NodeClient,
    session: Option<SessionSelector>,
    refresh: bool,
    presentation: Presentation,
) -> Result<(), CliError> {
    admitted(client)?;
    let scope = match session {
        Some(session) => UsageReportScope::Session {
            session: session.resolve(client).await?.id,
        },
        None => UsageReportScope::Machine,
    };
    let reports = client
        .call(ListUsageReports {
            scope,
            refresh: refresh_mode(refresh),
        })
        .await?;
    if presentation == Presentation::Json {
        return output::single(presentation, "", &reports).await;
    }
    let text = listing(&reports)?;
    Ok(io::out(text.as_bytes()).await?)
}

async fn inspect(
    client: &NodeClient,
    id: UsageReportId,
    refresh: bool,
    presentation: Presentation,
) -> Result<(), CliError> {
    admitted(client)?;
    // A new node process may not have indexed saved account report IDs yet.
    // Cached discovery restores those bindings without probing providers.
    let inventory = client
        .call(ListUsageReports {
            scope: UsageReportScope::Machine,
            refresh: LimitRefresh::Cached,
        })
        .await?;
    let reply = if inventory.policy == ExternalLookup::Off {
        UsageReportLookup::Off
    } else {
        client
            .call(InspectUsageReport {
                id,
                refresh: refresh_mode(refresh),
            })
            .await?
    };
    match &reply {
        UsageReportLookup::NotFound { id } => Err(CliError::UsageReportNotFound(id.clone())),
        UsageReportLookup::Off | UsageReportLookup::Found { .. }
            if presentation == Presentation::Json =>
        {
            output::single(presentation, "", &reply).await
        }
        UsageReportLookup::Off => Ok(io::out(LOOKUP_OFF.as_bytes()).await?),
        UsageReportLookup::Found {
            report,
            cost_visibility,
        } => {
            let mut text = String::new();
            render::entry(&mut text, report)?;
            cost_note(&mut text, *cost_visibility);
            Ok(io::out(text.as_bytes()).await?)
        }
    }
}

const LOOKUP_OFF: &str = "Account usage lookup is off on this host.\n";

fn listing(reports: &UsageReports) -> Result<String, std::fmt::Error> {
    if reports.policy == ExternalLookup::Off {
        return Ok(LOOKUP_OFF.to_owned());
    }
    let mut text = String::new();
    if reports.reports.is_empty() {
        text.push_str("No account usage reports on this host.\n");
    }
    for report in reports.reports.as_slice() {
        render::entry(&mut text, report)?;
    }
    for failure in reports.source_failures.as_slice() {
        writeln!(
            text,
            "{}: {}",
            failure.source,
            render::failure(&failure.failure)
        )?;
    }
    cost_note(&mut text, reports.cost_visibility);
    Ok(text)
}

fn cost_note(text: &mut String, visibility: CostVisibility) {
    if visibility == CostVisibility::Withheld {
        text.push_str("Credit balances and other restricted details are hidden for this device.\n");
    }
}

fn admitted(client: &NodeClient) -> Result<(), CliError> {
    if ACCOUNT_REPORTS_PROTOCOL.is_some_and(|required| client.protocol() >= required) {
        Ok(())
    } else {
        Err(CliError::UsageReportsUnsupported)
    }
}

fn refresh_mode(refresh: bool) -> LimitRefresh {
    if refresh {
        LimitRefresh::Refresh
    } else {
        LimitRefresh::Cached
    }
}
