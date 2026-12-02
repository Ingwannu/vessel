//! The streamed Usage API in Paseo 0.18.1, including per-account refresh.
//! JSON is confined to the transport boundary and projected to report types.

use std::{
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::{broadcast, mpsc};

use super::{
    super::transport::{PaseoClient, PaseoConnection, PaseoError, PaseoEvent, PaseoGeneration},
    NoticesError,
};

const USAGE_UPDATE: &str = "usage.list_reports.update";
const USAGE_RESPONSE: &str = "usage.list_reports.response";
const READ_TIMEOUT: Duration = Duration::from_secs(60);
static NEXT_READ: AtomicU64 = AtomicU64::new(1);

struct ReadId(String);

impl ReadId {
    fn reserve() -> Result<Self, NoticesError> {
        let number = NEXT_READ
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |next| {
                next.checked_add(1)
            })
            .map_err(|_exhausted| NoticesError::RequestIdsExhausted)?;
        Ok(Self(format!("gpui-usage-{number}")))
    }
}

/// An opaque daemon report identifier. A label can change or be shared.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
#[serde(transparent)]
pub struct ReportId(String);

/// Cached discovery and vendor refresh have different effects on the daemon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReportRead {
    /// Discover the current report set with the daemon's cache policy.
    Cached,
    /// Explicitly refresh all reports on the selected host.
    RefreshAll,
    /// Explicitly refresh only the selected report.
    RefreshAccount(ReportId),
}

impl ReportRead {
    fn message(&self, request: &ReadId) -> Value {
        match self {
            Self::Cached => {
                json!({"type":"usage.list_reports.request", "requestId":request.0, "forceRefresh":false})
            }
            Self::RefreshAll => {
                json!({"type":"usage.list_reports.request", "requestId":request.0, "forceRefresh":true})
            }
            Self::RefreshAccount(id) => json!({
                "type":"usage.list_reports.request", "requestId":request.0,
                "forceRefresh":true, "reportIds":[id.0]
            }),
        }
    }
}

/// A report streams independently from all other accounts on its host.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageReport {
    /// Stable selection identity on this daemon.
    pub id: ReportId,
    /// Human hint for choosing between accounts from the same source.
    account: Account,
    /// Provider or plugin source name, independent of the account label.
    pub source_label: String,
    /// Time of this attempt, successful or otherwise.
    #[serde(deserialize_with = "timestamp")]
    pub fetched_at: Option<chrono::DateTime<chrono::Utc>>,
    /// The status of the current attempt.
    pub report: ReportState,
    /// The last successful measurement belongs to this exact report ID.
    pub last_successful: Option<PreviousReport>,
}

impl UsageReport {
    /// Display a daemon-provided label if present. It has no identity meaning.
    #[must_use]
    pub fn account_label(&self) -> Option<&str> {
        self.account
            .label
            .as_deref()
            .filter(|label| !label.is_empty())
    }
}

#[derive(Debug, Deserialize)]
struct Account {
    label: Option<String>,
}

/// Retained quota is rendered with its original observation time.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviousReport {
    /// Time of the successful observation.
    #[serde(deserialize_with = "timestamp")]
    pub fetched_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Quota returned by the successful observation.
    pub report: UsageObservation,
}

/// Errors in a single account do not discard other accounts.
#[derive(Debug, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum ReportState {
    /// Fresh quota values are available.
    Available(UsageObservation),
    /// Daemon says the source is currently unable to serve quota.
    Unavailable,
    /// The source's data could not be collected.
    Error,
}

/// The fields shared by current and retained successful observations.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageObservation {
    /// Human plan name, when the source reports it.
    pub plan_label: Option<String>,
    /// Independently observed quota periods.
    pub windows: Vec<QuotaWindow>,
    /// Currency, credit or other non-percentage quota.
    #[serde(default)]
    pub balances: Vec<Balance>,
    /// Additional provider facts intended for this screen.
    #[serde(default)]
    pub details: Vec<Detail>,
}

/// Measurements within one quota period.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotaWindow {
    /// Provider's human-readable window name.
    pub label: String,
    /// Used percentage if known by the source.
    pub used_pct: Option<f64>,
    /// Remaining percentage if independently reported.
    pub remaining_pct: Option<f64>,
    /// Predicted exhaustion time, if reported.
    #[serde(default, deserialize_with = "optional_timestamp")]
    pub runs_out_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Next reset, if known.
    #[serde(default, deserialize_with = "optional_timestamp")]
    pub resets_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Source's status hint, when supplied.
    pub tone: Option<QuotaTone>,
}

/// Named balance with independently optional values.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Balance {
    /// Balance label chosen by the daemon source.
    pub label: String,
    /// Reported usage in the given unit.
    pub used: Option<f64>,
    /// Reported remaining balance in the given unit.
    pub remaining: Option<f64>,
    /// Reported limit in the given unit.
    pub limit: Option<f64>,
    /// Unit for all values in this row.
    pub unit: BalanceUnit,
}

/// Units supported by the Usage daemon wire.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BalanceUnit {
    /// United States dollars.
    Usd,
    /// Vendor credits.
    Credits,
    /// Counted requests.
    Requests,
    /// Counted tokens.
    Tokens,
}

/// A source-provided line of display data.
#[derive(Debug, Deserialize)]
pub struct Detail {
    /// Human field name.
    pub label: String,
    /// Human field value.
    pub value: String,
}

/// Semantic color comes from the source, with a neutral fallback in the UI.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuotaTone {
    /// No special status.
    Default,
    /// Healthy quota.
    Ok,
    /// Closing on a limit.
    Warning,
    /// In danger of hitting the limit.
    Danger,
}

#[derive(Deserialize)]
struct Envelope<T> {
    payload: T,
}

#[derive(Deserialize)]
struct UsageUpdate {
    report: UsageReport,
}

#[derive(Deserialize)]
struct UsageCompletion {
    #[serde(deserialize_with = "required_nullable_error")]
    error: Option<serde::de::IgnoredAny>,
}

#[derive(Deserialize)]
struct ConfigSnapshot {
    config: DaemonConfig,
}

#[derive(Deserialize)]
struct DaemonConfig {
    usage: Option<UsageSetting>,
}

#[derive(Deserialize)]
struct UsageSetting {
    enabled: Option<bool>,
}

/// Read whether the host enables usage before a source request. Recheck on
/// reconnect or any explicit refresh. The daemon still enforces policy itself.
///
/// # Errors
///
/// Returns transport refusal or a malformed acknowledgement.
pub async fn daemon_usage_enabled(
    client: &PaseoClient,
    generation: PaseoGeneration,
) -> Result<bool, NoticesError> {
    let value = client
        .request_on(
            generation,
            json!({"type":"get_daemon_config_request"}),
            "get_daemon_config_response",
        )
        .await?;
    let response: Envelope<ConfigSnapshot> = serde_json::from_value(value)?;
    Ok(response
        .payload
        .config
        .usage
        .and_then(|usage| usage.enabled)
        != Some(false))
}

/// Read reports from one authenticated generation and request. A bounded
/// consumer queue backpressures the collection. Overflow is surfaced because
/// success after a dropped report would falsely look like account removal.
///
/// Call on the desktop runtime, which owns the request deadline.
///
/// # Errors
///
/// Returns cancellation, timeout, receiver overflow, transport refusal, a
/// malformed response or a daemon-level failure.
pub async fn list_usage(
    client: &PaseoClient,
    generation: PaseoGeneration,
    read: &ReportRead,
    updates: &mpsc::Sender<UsageReport>,
) -> Result<(), NoticesError> {
    let request = ReadId::reserve()?;
    let mut connection = client.connection();
    let mut incoming = client.subscribe();
    let collect = async {
        client.send_on(generation, read.message(&request)).await?;
        receive(&mut incoming, generation, &request, updates).await
    };
    let disconnected = connection.wait_for(|state| {
        !matches!(state, PaseoConnection::Connected { generation: current, .. } if *current == generation)
    });
    tokio::select! {
        result = tokio::time::timeout(READ_TIMEOUT, collect) => {
            match result {
                Ok(result) => result,
                Err(_elapsed) => Err(NoticesError::UsageTimeout),
            }
        }
        _ = disconnected => Err(NoticesError::UsageCancelled),
        () = updates.closed() => Err(NoticesError::UsageCancelled),
    }
}

async fn receive(
    incoming: &mut broadcast::Receiver<PaseoEvent>,
    expected: PaseoGeneration,
    request: &ReadId,
    updates: &mpsc::Sender<UsageReport>,
) -> Result<(), NoticesError> {
    loop {
        let frame = match incoming.recv().await {
            Ok(frame) => frame,
            Err(broadcast::error::RecvError::Lagged(_)) => return Err(NoticesError::UsageLagged),
            Err(broadcast::error::RecvError::Closed) => return Err(NoticesError::UsageCancelled),
        };
        if let PaseoEvent::Session {
            generation,
            message,
        } = frame
            && generation == expected
        {
            match decode(&message, request)? {
                Some(Reply::Report(report)) => {
                    updates
                        .send(*report)
                        .await
                        .map_err(|_closed| NoticesError::UsageCancelled)?;
                }
                Some(Reply::Complete) => return Ok(()),
                None => {}
            }
        }
    }
}

enum Reply {
    Report(Box<UsageReport>),
    Complete,
}

fn decode(value: &Value, request: &ReadId) -> Result<Option<Reply>, NoticesError> {
    if value.pointer("/payload/requestId").and_then(Value::as_str) != Some(request.0.as_str()) {
        return Ok(None);
    }
    match value.get("type").and_then(Value::as_str) {
        Some(USAGE_UPDATE) => {
            let update = Envelope::<UsageUpdate>::deserialize(value)?;
            Ok(Some(Reply::Report(Box::new(update.payload.report))))
        }
        Some(USAGE_RESPONSE) => {
            let completion = Envelope::<UsageCompletion>::deserialize(value)?;
            if completion.payload.error.is_some() {
                return Err(NoticesError::Usage);
            }
            Ok(Some(Reply::Complete))
        }
        Some("rpc_error") => {
            let code = value.pointer("/payload/code").and_then(Value::as_str);
            Err(
                if matches!(
                    code,
                    Some("access_denied" | "permission_denied" | "forbidden")
                ) {
                    PaseoError::PermissionDenied.into()
                } else {
                    NoticesError::Usage
                },
            )
        }
        _ => Ok(None),
    }
}

fn required_nullable_error<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<serde::de::IgnoredAny>, D::Error> {
    Option::deserialize(deserializer)
}

fn timestamp<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<chrono::DateTime<chrono::Utc>>, D::Error> {
    let raw = String::deserialize(deserializer)?;
    Ok(parse_timestamp(&raw))
}

fn optional_timestamp<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<chrono::DateTime<chrono::Utc>>, D::Error> {
    let raw = Option::<String>::deserialize(deserializer)?;
    Ok(raw.as_deref().and_then(parse_timestamp))
}

fn parse_timestamp(raw: &str) -> Option<chrono::DateTime<chrono::Utc>> {
    chrono::DateTime::parse_from_rfc3339(raw)
        .ok()
        .map(|at| at.to_utc())
}

#[cfg(test)]
mod tests;
