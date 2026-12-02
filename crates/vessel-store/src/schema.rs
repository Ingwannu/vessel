//! The database schema and its forward-only migrations.
//!
//! The version lives in `SQLite`'s `PRAGMA user_version`. Each entry of
//! [`MIGRATIONS`] (in `migrations`, with each version's SQL) moves the
//! schema up by one version; existing entries are never edited once
//! released, only appended to. A database newer than this build is refused
//! rather than guessed at.

#[cfg(test)]
mod background;
#[cfg(test)]
mod labels;
mod listing;
mod migrations;
mod mutation_time;
#[cfg(test)]
mod provider_history;
mod restart_migration;
mod workspace_lifecycle;
mod workspace_registry;

/// The label append (schema 23) follows the mutation clock (22); integration rebinds here.
/// Keep package placement outside the full migration list's shrinking budget.
const WORKSPACE_LABELS_SCHEMA: usize = mutation_time::MUTATION_TIME_SCHEMA.saturating_add(1);

/// ADR 0089's notification claims (schema 24) follow the labels. On the
/// staging line they followed the listing (`BACKGROUND_SCHEMA`); rebased
/// onto the node line they append after its two newer migrations, so no
/// released version changes meaning.
const NOTIFICATION_CLAIMS_SCHEMA: usize = WORKSPACE_LABELS_SCHEMA.saturating_add(1);

const RESTART_SCHEMA: usize = NOTIFICATION_CLAIMS_SCHEMA.saturating_add(1);

// The workspace lifecycle append follows the released restart schema 25.
const WORKSPACE_LIFECYCLE_SCHEMA: usize = RESTART_SCHEMA.saturating_add(1);

const PROVIDER_HISTORY_SCHEMA: usize = WORKSPACE_LIFECYCLE_SCHEMA.saturating_add(1);

const PROMPT_RECEIPTS_SCHEMA: usize = PROVIDER_HISTORY_SCHEMA.saturating_add(1);

// Diagnostic schema projection reads the canonical migration list only.
mod diagnostics;
pub(super) use diagnostics::{DiagnosticSchemaError, version as diagnostic_version};

use rusqlite::Connection;

#[cfg(test)]
use self::migrations::LABELS_SCHEMA;
use self::migrations::{INBOX, MIGRATIONS};
use crate::error::StoreError;

/// Bring the database to the newest schema.
pub(crate) fn migrate(connection: &mut Connection) -> Result<(), StoreError> {
    let found: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    let supported = i64::try_from(MIGRATIONS.len()).unwrap_or(i64::MAX);
    if found > supported {
        return Err(StoreError::NewerSchema { found, supported });
    }
    let done = usize::try_from(found).unwrap_or(0);
    let pending = MIGRATIONS.get(done..).unwrap_or_default();
    if pending.is_empty() {
        return Ok(());
    }
    let transaction = connection.transaction()?;
    for migration in pending {
        transaction.execute_batch(migration)?;
    }
    if pending.contains(&INBOX) {
        crate::inbox::backfill(&transaction)?;
    }
    transaction.pragma_update(None, "user_version", supported)?;
    transaction.commit()?;
    tracing::info!(
        from = found,
        to = supported,
        "migrated the event log schema"
    );
    Ok(())
}

/// Rebuild only the inbox projection in the rollback fixture. Reapplying
/// later migrations would also mutate tables the fixture did not roll back.
#[cfg(test)]
pub(crate) fn replay_inbox_after_rollback(connection: &mut Connection) {
    let transaction = connection.transaction().unwrap();
    transaction.execute_batch(INBOX).unwrap();
    crate::inbox::backfill(&transaction).unwrap();
    transaction.commit().unwrap();
}

/// Settings every connection needs.
pub(crate) fn configure(connection: &Connection) -> Result<(), StoreError> {
    // Wait for a lock instead of failing at once; only the checkpoint and
    // migrations ever hold one long.
    connection.busy_timeout(std::time::Duration::from_secs(5))?;
    connection.pragma_update(None, "foreign_keys", true)?;
    crate::subagents::configure(connection)?;
    Ok(())
}

/// Settings for the writer connection: WAL so readers never block on it,
/// and `synchronous=NORMAL` so a commit does not `fsync` (WAL syncs at
/// checkpoints; a power cut may lose the last commits, a crash does not).
pub(crate) fn configure_writer(connection: &Connection) -> Result<(), StoreError> {
    configure(connection)?;
    let mode: String =
        connection.pragma_update_and_check(None, "journal_mode", "wal", |row| row.get(0))?;
    if !mode.eq_ignore_ascii_case("wal") {
        tracing::warn!(%mode, "the event log could not switch to WAL mode");
    }
    connection.pragma_update(None, "synchronous", "normal")?;
    Ok(())
}
