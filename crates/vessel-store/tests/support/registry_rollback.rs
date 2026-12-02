//! Shared test-only rollback for fixtures with different session/device builders.

pub(crate) fn undo_registry_schema(connection: &rusqlite::Connection) {
    // The fixtures start at the current schema. Rewind later session columns
    // too so the forward migration sees the same schema as a historical store.
    // First remove migration 28. Dropping its main table also drops its
    // insert/delete triggers and the associated index.
    connection
        .execute_batch(
            "DROP TABLE timeline_admissions;
             DROP TABLE timeline_admission_usage;
             DROP TABLE timeline_admission_meta;",
        )
        .unwrap();
    connection
        .execute_batch("ALTER TABLE sessions DROP COLUMN provider_history_home;")
        .unwrap();
    connection
        .execute_batch("DROP TABLE IF EXISTS restart_state; DROP TABLE IF EXISTS restart_control;")
        .unwrap();
    // Remove only A6's later append before rewinding this predecessor. Older
    // fixture heads legitimately have no labels append; registry assertions stay.
    connection.execute_batch("DROP TABLE IF EXISTS workspace_label_assignments; DROP TABLE IF EXISTS workspace_label_catalog;").unwrap();
    // A8: undo the worker append before the unchanged head rollback SQL.
    connection
        .execute_batch("DROP TABLE IF EXISTS notification_claims;")
        .unwrap();
    connection
        .execute_batch(
            "DROP TABLE schedule_run_bindings;
         DROP TABLE workspace_archive_claims;
         DROP TABLE workspace_registry_resources;
         DROP TABLE workspace_registry_reservations;
         DROP TABLE workspace_registry_meta;
         DROP TABLE workspace_registry;",
        )
        .unwrap();
}
