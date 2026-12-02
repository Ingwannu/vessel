//! Canonical append order; SQL bodies and relative version constants stay in parent.
//!
//! [Decision Log]
//! - Purpose: keep future append-only registrations out of the SQL body's size budget.
//! - Choice: move the existing array, without an allocator, new registry or SQL change.
//! - Invariant: integration appends here; the parent re-export preserves schema callers.
use super::{
    INBOX, LABELS, SIDE_CONTEXT, SUBAGENT_RELATIONS, TITLE_ORIGIN, USAGE_LEDGER, V1, V2, V3, V4,
    V5, V6, V7, V8, V9, V10, V11, V12, V13,
};

/// Every migration, oldest first. Index `n` takes the schema from version
/// `n` to `n + 1`.
pub(in crate::schema) const MIGRATIONS: &[&str; super::super::PROMPT_RECEIPTS_SCHEMA] = &[
    V1,
    V2,
    V3,
    V4,
    V5,
    V6,
    V7,
    V8,
    V9,
    V10,
    V11,
    V12,
    V13,
    SIDE_CONTEXT,
    USAGE_LEDGER,
    INBOX,
    LABELS,
    TITLE_ORIGIN,
    SUBAGENT_RELATIONS,
    super::super::workspace_registry::SQL,
    super::super::listing::SQL,
    super::super::mutation_time::SQL,
    crate::workspace_labels::MIGRATION,
    crate::notification_claims::SCHEMA,
    super::super::restart_migration::RESTART,
    super::super::workspace_lifecycle::SQL,
    "ALTER TABLE sessions ADD COLUMN provider_history_home TEXT;",
    crate::timeline_admission::SQL,
];
