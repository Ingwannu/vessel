//! Verify the binding append against the actual predecessor migration sequence.

use super::{MIGRATIONS, WORKSPACE_LIFECYCLE_SCHEMA, migrate};
use rusqlite::Connection;
use vessel_proto::{HarnessKind, SessionId, SessionInfo, SessionMode, SessionSpec};

#[test]
fn upgrades_schema_26_without_inventing_a_provider_history_binding() {
    let mut connection = Connection::open_in_memory().unwrap();
    for migration in MIGRATIONS.iter().take(WORKSPACE_LIFECYCLE_SCHEMA) {
        connection.execute_batch(migration).unwrap();
    }
    connection
        .pragma_update(
            None,
            "user_version",
            i64::try_from(WORKSPACE_LIFECYCLE_SCHEMA).unwrap(),
        )
        .unwrap();
    let bindings: u32 = connection
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('sessions') WHERE name = 'provider_history_home'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(bindings, 0);

    let session = SessionInfo::new(
        SessionId::random(),
        SessionSpec::new(
            HarnessKind::Codex,
            SessionMode::Structured {
                model: None,
                resume: None,
                options: Vec::new(),
            },
        ),
        chrono::DateTime::UNIX_EPOCH,
    );
    crate::log::create_session(&connection, &session).unwrap();

    migrate(&mut connection).unwrap();
    migrate(&mut connection).unwrap();
    let version: i64 = connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, i64::try_from(MIGRATIONS.len()).unwrap());
    let (spec, binding): (String, Option<String>) = connection
        .query_row(
            "SELECT spec, provider_history_home FROM sessions WHERE id = ?1",
            [session.id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(spec, crate::codec::encode(&session.spec).unwrap());
    assert_eq!(binding, None);
}
