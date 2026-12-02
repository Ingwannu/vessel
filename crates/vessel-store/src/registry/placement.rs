//! Runtime registration of project roots (ADR 0106): a project root where work
//! starts finds or creates its `Local` registry workspace in one writer
//! savepoint; removal archives the workspaces it strands; session membership is
//! derived from each session's stored place rather than written per session.
//!
//! [Decision Log]
//! - Purpose: before this, nothing in production created a registry workspace,
//!   so labels, scripts and services had nothing to attach to.
//! - Reference: Paseo `findOrCreateWorkspaceForDirectory`
//!   (`workspace-provisioning-service.ts` 356-375) picks the oldest active,
//!   foreground workspace at the path and creates one otherwise; membership is
//!   the agent's own `workspaceId`.
//! - Choice: lookup and insert share one savepoint, so two starts at one root
//!   cannot each create a workspace; the caller passes the fresh id. No row per
//!   session or terminal: lifetime row caps would make creation refuse forever
//!   (node reviewer, coordinator ruling 2026-11-16). Worktrees are not
//!   registered here (`root()` maps `Local` to the project root).
//! - Effect: `workspace.registry` lists one workspace per opened project root
//!   with its placed, non-archived sessions as derived members.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use chrono::{DateTime, Utc};
use rusqlite::{Connection, OptionalExtension as _, params};
use vessel_proto::registry::{
    RegistryRevision, WorkspaceAutomation, WorkspaceBacking, WorkspaceDescriptor,
    WorkspaceLifecycle, WorkspaceMembership, WorkspacePin, WorkspaceResource, WorkspaceVisibility,
};
use vessel_proto::workspace::{ProjectInfo, ProjectState};
use vessel_proto::{ProjectId, WorkspaceId};

use super::{RegistryChange, RegistryRecord, decode, write};
use crate::StoreError;
use crate::codec::{session_id_from_sql, time_from_sql};

/// Archived `Local` records kept beyond this are pruned oldest first; they
/// never count toward [`super::MAX_WORKSPACES`] (ADR 0082 amendment).
pub const MAX_ARCHIVED_WORKSPACES: usize = super::MAX_WORKSPACES;

/// A project root where work starts, as the node resolved it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placement {
    /// The registered project.
    pub project: ProjectId,
    /// Its root directory.
    pub path: PathBuf,
}

/// Selects whether a fresh Local workspace gets explicit lifecycle ownership.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Registration {
    Legacy,
    Explicit,
}

/// Find or create `placement`'s workspace; a new one takes `fresh` and `at`.
#[derive(Debug)]
pub(crate) struct Register {
    pub(crate) placement: Placement,
    pub(crate) fresh: WorkspaceId,
    pub(crate) at: DateTime<Utc>,
    pub(crate) registration: Registration,
}

/// `None` when the project is no longer recorded: a start that resolved its
/// root just before legacy removal can reach the writer after
/// `ForgetProject`, and a workspace inserted then would never be archived
/// (the bootstrap skips projects with a record). Both writes run on the one
/// writer, so checking the `projects` row in this savepoint closes the race
/// without a lock (node reviewer R1).
pub(crate) fn register(
    connection: &Connection,
    register: &Register,
) -> Result<Option<(WorkspaceId, RegistryChange)>, StoreError> {
    if !project_current(connection, register)? {
        return Ok(None);
    }
    let placement = &register.placement;
    let mut matching = project_descriptors(connection, placement.project, register.registration)?;
    matching.retain(|descriptor| {
        descriptor.path == placement.path
            && descriptor.visibility == WorkspaceVisibility::Foreground
            && descriptor.backing == WorkspaceBacking::Local
            && (register.registration == Registration::Explicit
                || descriptor.lifecycle == WorkspaceLifecycle::Active)
    });
    // Explicit opening can race an archive after the node's initial lookup.
    // Keep that identity for the lifecycle owner instead of creating a twin.
    matching.sort_by_key(|row| {
        (
            row.lifecycle != WorkspaceLifecycle::Active,
            row.created_at,
            row.id,
        )
    });
    if let Some(found) = matching.first() {
        return Ok(Some((found.id, RegistryChange::Unchanged)));
    }
    let descriptor = WorkspaceDescriptor {
        id: register.fresh,
        project: register.placement.project,
        path: register.placement.path.clone(),
        title: None,
        automation: WorkspaceAutomation::Allowed,
        pin: WorkspacePin::default(),
        backing: WorkspaceBacking::Local,
        lifecycle: WorkspaceLifecycle::Active,
        visibility: WorkspaceVisibility::Foreground,
        created_at: register.at,
        revision: RegistryRevision::ZERO,
    };
    let record = RegistryRecord {
        descriptor,
        recovery: None,
    };
    match register.registration {
        Registration::Legacy => write::put(connection, &record, None)?,
        Registration::Explicit => write::publish_local_open(connection, &record)?,
    }
    write::bump_revision(connection)?;
    Ok(Some((register.fresh, RegistryChange::Changed)))
}

fn project_current(connection: &Connection, register: &Register) -> Result<bool, StoreError> {
    let placement = &register.placement;
    if register.registration == Registration::Legacy {
        return connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM projects WHERE id=?1)",
                [placement.project.to_string()],
                |row| row.get(0),
            )
            .map_err(StoreError::from);
    }

    let info: Option<String> = connection
        .query_row(
            "SELECT info FROM projects WHERE id=?1",
            [placement.project.to_string()],
            |row| row.get(0),
        )
        .optional()?;
    let Some(info) = info else { return Ok(false) };
    let project: ProjectInfo = decode(&info)?;
    if project.id != placement.project
        || project.root != placement.path
        || project.state != ProjectState::Ready
    {
        return Err(StoreError::RegistryConflict);
    }
    Ok(true)
}

fn project_descriptors(
    connection: &Connection,
    project: ProjectId,
    registration: Registration,
) -> Result<Vec<WorkspaceDescriptor>, StoreError> {
    let sql = match registration {
        Registration::Legacy => {
            "SELECT descriptor FROM workspace_registry w WHERE project=?1
            AND NOT EXISTS(SELECT 1 FROM workspace_registry_reservations r WHERE r.id=w.id)"
        }
        Registration::Explicit => "SELECT descriptor FROM workspace_registry WHERE project=?1",
    };
    let mut statement = connection.prepare_cached(sql)?;
    let mut rows = statement.query(params![project.to_string()])?;
    let mut found = Vec::new();
    while let Some(row) = rows.next()? {
        let text: String = row.get(0)?;
        found.push(decode(&text)?);
    }
    Ok(found)
}

/// Legacy project removal archives the project's own `Local` Active
/// workspaces in its own savepoint (Paseo TRACKER 258), then prunes archived
/// `Local` records beyond [`MAX_ARCHIVED_WORKSPACES`], oldest first.
pub(crate) fn archive_stranded(
    connection: &Connection,
    project: ProjectId,
    at: DateTime<Utc>,
) -> Result<RegistryChange, StoreError> {
    let mut change = RegistryChange::Unchanged;
    for mut descriptor in project_descriptors(connection, project, Registration::Legacy)? {
        if descriptor.backing != WorkspaceBacking::Local
            || descriptor.lifecycle != WorkspaceLifecycle::Active
        {
            continue;
        }
        let expected = descriptor.revision;
        descriptor.revision = expected
            .next()
            .ok_or(StoreError::RegistryRevisionExhausted)?;
        descriptor.lifecycle = WorkspaceLifecycle::Archived { at };
        write::put(
            connection,
            &RegistryRecord {
                descriptor,
                recovery: None,
            },
            Some(expected),
        )?;
        change = RegistryChange::Changed;
    }
    if change == RegistryChange::Changed {
        super::retirement::prune(connection)?;
        write::bump_revision(connection)?;
    }
    Ok(change)
}

/// Each placed, non-archived session at a project root belongs to that
/// project's oldest Active `Local` workspace (Paseo's `agent.workspaceId`),
/// unless an explicit membership row already names it.
pub(crate) fn derived_memberships(
    connection: &Connection,
    workspaces: &[WorkspaceDescriptor],
    explicit: &[WorkspaceMembership],
) -> Result<Vec<WorkspaceMembership>, StoreError> {
    let mut statement =
        connection.prepare_cached("SELECT id FROM workspace_registry_reservations")?;
    let provisioned = statement
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<HashSet<_>, _>>()?;
    let mut owners: Vec<(ProjectId, WorkspaceId, DateTime<Utc>)> = Vec::new();
    for descriptor in workspaces {
        let live = descriptor.lifecycle == WorkspaceLifecycle::Active
            && descriptor.visibility == WorkspaceVisibility::Foreground
            && descriptor.backing == WorkspaceBacking::Local;
        if !live || provisioned.contains(&descriptor.id.to_string()) {
            continue;
        }
        match owners
            .iter_mut()
            .find(|(project, ..)| *project == descriptor.project)
        {
            Some(owner) if (descriptor.created_at, descriptor.id) < (owner.2, owner.1) => {
                owner.1 = descriptor.id;
                owner.2 = descriptor.created_at;
            }
            Some(_) => {}
            None => owners.push((descriptor.project, descriptor.id, descriptor.created_at)),
        }
    }
    if owners.is_empty() {
        return Ok(Vec::new());
    }
    let mut claimed = HashSet::new();
    for member in explicit {
        if let WorkspaceResource::Session { session } = member.resource {
            let _new = claimed.insert(session);
        }
    }
    let owner_of: HashMap<String, WorkspaceId> = owners
        .into_iter()
        .map(|(project, workspace, _)| (project.to_string(), workspace))
        .collect();
    // One scan of placed sessions for every project, not one per project.
    let mut statement = connection.prepare_cached(
        "SELECT json_extract(spec,'$.place.project'), id FROM sessions \
         WHERE archived_at IS NULL AND json_extract(spec,'$.place.kind')='project' \
         ORDER BY created_at,id",
    )?;
    let mut rows = statement.query([])?;
    let mut derived = Vec::new();
    while let Some(row) = rows.next()? {
        let project: Option<String> = row.get(0)?;
        let Some(&workspace) = project.as_ref().and_then(|project| owner_of.get(project)) else {
            continue;
        };
        let id: String = row.get(1)?;
        let session = session_id_from_sql(&id)?;
        if !claimed.contains(&session) {
            derived.push(WorkspaceMembership {
                workspace,
                resource: WorkspaceResource::Session { session },
            });
        }
    }
    Ok(derived)
}

/// Bootstrap (node start, one shot per project): projects that have placed,
/// non-archived sessions and no registry record in any lifecycle, each with
/// its earliest such session's creation time.
pub(crate) fn unregistered_placed(
    connection: &Connection,
) -> Result<Vec<(ProjectId, DateTime<Utc>)>, StoreError> {
    let mut statement = connection.prepare_cached(
        "SELECT json_extract(spec,'$.place.project'), MIN(created_at) FROM sessions \
         WHERE archived_at IS NULL AND json_extract(spec,'$.place.kind')='project' \
         AND NOT EXISTS (SELECT 1 FROM workspace_registry_resources r WHERE r.kind='session' AND r.resource=sessions.id) \
         AND json_extract(spec,'$.place.project') NOT IN (SELECT project FROM workspace_registry w \
              WHERE NOT EXISTS(SELECT 1 FROM workspace_registry_reservations r WHERE r.id=w.id)) \
         GROUP BY json_extract(spec,'$.place.project') \
         ORDER BY json_extract(spec,'$.place.project')",
    )?;
    let mut rows = statement.query([])?;
    let mut found = Vec::new();
    while let Some(row) = rows.next()? {
        let project: String = row.get(0)?;
        let earliest: i64 = row.get(1)?;
        let project: ProjectId =
            decode(&serde_json::to_string(&project).map_err(StoreError::Encode)?)?;
        found.push((project, time_from_sql(earliest)));
    }
    Ok(found)
}
