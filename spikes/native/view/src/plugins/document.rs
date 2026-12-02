//! One revisioned plugin document, scoped to the screen's original admission.

use std::collections::BTreeMap;
use std::fmt;

use vessel_proto::RawJson;
use vessel_proto::plugins::{
    ContributionId, PluginId, PluginSettingsRead, PluginSettingsWrite, ReadPluginSettings,
    SettingsMessage, SettingsRevision, WritePluginSettings,
};

use crate::connection::ConnectionContext;
use crate::devices::Ticket;

use super::{Problem, Reply, Request, SelectBinding};

/// The existing settings RPCs this editor uses.
#[derive(Clone, PartialEq, Eq)]
pub enum DocumentRequest {
    /// Read the original document.
    Read(ReadPluginSettings),
    /// Save the full document at its last read revision.
    Write(WritePluginSettings),
}

impl fmt::Debug for DocumentRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Read(_) => "DocumentRequest::Read",
            Self::Write(_) => "DocumentRequest::Write",
        })
    }
}

/// The observed reply. Its values are private to the editor.
#[derive(Clone, PartialEq, Eq)]
pub enum DocumentReply {
    /// The original document's revision and values.
    Read(PluginSettingsRead),
    /// A save acknowledgement, conflict, or validation failure.
    Written(PluginSettingsWrite),
}

impl fmt::Debug for DocumentReply {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Read(_) => "DocumentReply::Read",
            Self::Written(_) => "DocumentReply::Written",
        })
    }
}

/// The reason a settings document needs a reload before another edit.
#[derive(Debug)]
pub enum DocumentIssue {
    /// The schema or another editor refused the write.
    Document(SettingsMessage),
    /// A connection or RPC problem.
    Transport(Problem),
    /// The bound values could not be opened as a document.
    Invalid,
}

#[derive(Clone, Copy)]
enum Pending {
    Read(Ticket),
    Save(Ticket),
}

struct Snapshot {
    revision: SettingsRevision,
    // Keep each opaque value's JSON intact when updating its sibling.
    values: BTreeMap<String, RawJson>,
}

/// The editor holds at most one read or save for an installation.
pub struct Document {
    identity: Ticket,
    connection: ConnectionContext,
    plugin: PluginId,
    binding: SelectBinding,
    pending: Option<Pending>,
    snapshot: Option<Snapshot>,
    issue: Option<DocumentIssue>,
}

impl fmt::Debug for Document {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Document").finish_non_exhaustive()
    }
}

impl Document {
    /// Start empty at the connection and declared property chosen in Settings.
    #[must_use]
    pub const fn new(
        identity: Ticket,
        connection: ConnectionContext,
        plugin: PluginId,
        binding: SelectBinding,
    ) -> Self {
        Self {
            identity,
            connection,
            plugin,
            binding,
            pending: None,
            snapshot: None,
            issue: None,
        }
    }

    /// The unique opening, retained by UI callbacks from this editor.
    #[must_use]
    pub const fn identity(&self) -> Ticket {
        self.identity
    }

    /// The original authenticated host and epoch.
    #[must_use]
    pub const fn connection(&self) -> &ConnectionContext {
        &self.connection
    }

    /// The original declaration which determines both the property and choices.
    #[must_use]
    pub const fn binding(&self) -> &SelectBinding {
        &self.binding
    }

    /// The selected property from the last acknowledged document.
    #[must_use]
    pub fn selected(&self) -> Option<String> {
        let value = self
            .snapshot
            .as_ref()?
            .values
            .get(self.binding.key.as_str())?;
        serde_json::from_str(value.as_text()).ok()
    }

    /// Whether there is a read still in flight.
    #[must_use]
    pub const fn reading(&self) -> bool {
        matches!(self.pending, Some(Pending::Read(_)))
    }

    /// Whether there is a save still in flight.
    #[must_use]
    pub const fn saving(&self) -> bool {
        matches!(self.pending, Some(Pending::Save(_)))
    }

    /// The latest error, displayed inline with Reload.
    #[must_use]
    pub const fn issue(&self) -> Option<&DocumentIssue> {
        self.issue.as_ref()
    }

    /// A failed or unacknowledged write must be reread before editing again.
    #[must_use]
    pub const fn can_edit(&self) -> bool {
        self.pending.is_none() && self.snapshot.is_some() && self.issue.is_none()
    }

    /// Read or reload after the previous operation has settled.
    pub fn read(&mut self, ticket: Ticket) -> Option<Request> {
        if self.pending.is_some() {
            return None;
        }
        self.pending = Some(Pending::Read(ticket));
        Some(Request::Document(
            self.connection.clone(),
            DocumentRequest::Read(ReadPluginSettings {
                plugin: self.plugin.clone(),
                settings: self.binding.settings.clone(),
            }),
        ))
    }

    /// Save a declared choice, preserving the document's sibling properties.
    pub fn save(&mut self, ticket: Ticket, choice: &ContributionId) -> Option<Request> {
        if !self.can_edit()
            || !self
                .binding
                .options
                .iter()
                .any(|option| &option.id == choice)
        {
            return None;
        }
        if self.selected().as_deref() == Some(choice.as_str()) {
            return None;
        }
        let snapshot = self.snapshot.as_ref()?;
        let value = RawJson::from_serialize(&choice.as_str()).ok()?;
        let mut values = snapshot.values.clone();
        drop(values.insert(self.binding.key.as_str().to_owned(), value));
        let values = RawJson::from_serialize(&values).ok()?;
        self.pending = Some(Pending::Save(ticket));
        Some(Request::Document(
            self.connection.clone(),
            DocumentRequest::Write(WritePluginSettings {
                plugin: self.plugin.clone(),
                settings: self.binding.settings.clone(),
                revision: snapshot.revision.clone(),
                values,
            }),
        ))
    }

    /// Verify a response's ticket before consuming it.
    #[must_use]
    pub fn awaits(&self, ticket: Ticket) -> bool {
        match self.pending {
            Some(Pending::Read(held) | Pending::Save(held)) => held == ticket,
            None => false,
        }
    }

    /// Accept the matching operation on this editor only.
    pub fn answered(&mut self, ticket: Ticket, reply: Result<Reply, Problem>) {
        if !self.awaits(ticket) {
            return;
        }
        let operation = self.pending.take();
        match (operation, reply) {
            (
                Some(Pending::Read(_)),
                Ok(Reply::Document(DocumentReply::Read(PluginSettingsRead::Ready {
                    revision,
                    values,
                }))),
            )
            | (
                Some(Pending::Save(_)),
                Ok(Reply::Document(DocumentReply::Written(PluginSettingsWrite::Saved {
                    revision,
                    values,
                }))),
            ) => {
                self.snapshot = serde_json::from_str(values.as_text())
                    .ok()
                    .map(|values| Snapshot { revision, values });
                self.issue = self.snapshot.is_none().then_some(DocumentIssue::Invalid);
            }
            (
                Some(Pending::Read(_)),
                Ok(Reply::Document(DocumentReply::Read(PluginSettingsRead::Invalid {
                    error, ..
                }))),
            )
            | (
                Some(Pending::Save(_)),
                Ok(Reply::Document(DocumentReply::Written(
                    PluginSettingsWrite::Invalid { error }
                    | PluginSettingsWrite::Conflict { error },
                ))),
            ) => self.issue = Some(DocumentIssue::Document(error)),
            (_, Err(problem)) => self.issue = Some(DocumentIssue::Transport(problem)),
            _ => self.issue = Some(DocumentIssue::Invalid),
        }
    }
}
