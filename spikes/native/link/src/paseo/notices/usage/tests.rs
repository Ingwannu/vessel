//! Correlation and typed reports from the pinned Paseo Usage messages.

use super::*;

#[test]
fn a_targeted_refresh_sends_the_opaque_id_with_force_refresh() {
    let request = ReadId("mine".into());
    let target = ReportId("opaque/account:v2".into());
    assert_eq!(
        ReportRead::RefreshAccount(target).message(&request),
        json!({
            "type":"usage.list_reports.request",
            "requestId":"mine",
            "forceRefresh":true,
            "reportIds":["opaque/account:v2"]
        })
    );
    assert_eq!(
        ReportRead::Cached.message(&request).get("forceRefresh"),
        Some(&json!(false))
    );
}

#[test]
fn report_and_completion_are_isolated_by_request_id() {
    let request = ReadId("mine".into());
    let other = ReadId("other".into());
    let update = json!({
        "type": USAGE_UPDATE,
        "payload": {
            "requestId": "mine",
            "report": {
                "id": "uid",
                "account": {"label": "Account A"},
                "fetchedAt": "2026-12-02T04:00:00Z",
                "sourceId": "fixture",
                "sourceLabel": "Gate Meter",
                "report": {
                    "status": "available",
                    "windows": [{"id":"hour", "label":"Hourly", "usedPct":37, "remainingPct":null}]
                }
            }
        }
    });
    assert!(decode(&update, &other).unwrap().is_none());
    let Some(Reply::Report(report)) = decode(&update, &request).unwrap() else {
        panic!("expected a correlated Usage update");
    };
    assert_eq!(report.account_label(), Some("Account A"));
    let ReportState::Available(observation) = &report.report else {
        panic!("expected a usable report");
    };
    assert_eq!(
        observation
            .windows
            .first()
            .and_then(|window| window.used_pct),
        Some(37.0)
    );
    assert!(matches!(
        decode(
            &json!({"type":USAGE_RESPONSE,"payload":{"requestId":"mine","error":null}}),
            &request
        ),
        Ok(Some(Reply::Complete))
    ));
}

#[test]
fn a_failed_completion_cannot_authorize_a_smaller_inventory() {
    let failure = json!({
        "type": USAGE_RESPONSE,
        "payload": {"requestId":"mine","error":"source returned an error"}
    });
    assert!(matches!(
        decode(&failure, &ReadId("mine".into())),
        Err(NoticesError::Usage)
    ));
    assert!(decode(&failure, &ReadId("other".into())).unwrap().is_none());
}

#[test]
fn a_streamed_usage_permission_refusal_preserves_its_class() {
    let refusal = json!({
        "type":"rpc_error",
        "payload":{
            "requestId":"mine",
            "requestType":"usage.list_reports.request",
            "code":"access_denied",
            "error":"Access denied"
        }
    });
    assert!(matches!(
        decode(&refusal, &ReadId("mine".into())),
        Err(NoticesError::Transport(PaseoError::PermissionDenied))
    ));
}
