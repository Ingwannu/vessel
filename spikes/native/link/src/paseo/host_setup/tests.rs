use base64::{
    Engine as _,
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
};
use serde_json::json;

use super::{ConnectionKind, HostConnection, SetupError};

#[test]
fn host_review_hides_password_and_refuses_cleartext_network_access() {
    let target =
        HostConnection::parse("wss://daemon.invalid/ws?password=fixture-secret".to_owned());
    assert!(matches!(target, Ok(target)
        if target.review().kind == ConnectionKind::Tls
            && target.review().endpoint == "daemon.invalid:443"
            && !format!("{target:?}").contains("fixture-secret")));
    assert!(matches!(
        HostConnection::parse("ws://daemon.invalid/ws?password=fixture-secret".to_owned()),
        Err(SetupError::TlsRequired)
    ));
    let loopback = HostConnection::parse("localhost:7767".to_owned());
    assert!(matches!(loopback, Ok(target) if target.review().endpoint == "127.0.0.1:7767"));
    assert!(matches!(
        HostConnection::parse("ssh://operator:fixture-secret@daemon.invalid".to_owned()),
        Err(SetupError::InvalidConnection)
    ));
}

#[test]
fn relay_review_extracts_only_public_identity_from_the_v2_offer() {
    let key = STANDARD.encode([1_u8; 32]);
    let offer = json!({
        "v": 2, "serverId": "srv_expected", "daemonPublicKeyB64": key,
        "relay": {"endpoint": "relay.invalid:443", "useTls": true},
        "minimumSecurityMode": "protected"
    });
    let encoded = URL_SAFE_NO_PAD.encode(offer.to_string());
    let target = HostConnection::parse(format!("#offer={encoded}"));
    assert!(matches!(target, Ok(target)
        if target.review().relay.as_ref().is_some_and(|identity| {
            identity.endpoint == "relay.invalid:443"
                && identity.server_id == "srv_expected"
                && identity.fingerprint.len() == 64
        }) && !format!("{target:?}").contains(&encoded)));
}
