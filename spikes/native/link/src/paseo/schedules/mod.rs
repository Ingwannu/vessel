//! Schedule-specific Paseo RPC. JSON is confined to the transport boundary;
//! the app receives typed records and owns the currently visible visit.
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use super::transport::{PaseoClient, PaseoError, PaseoGeneration};

mod wire;

use wire::Detail;
pub use wire::{
    AgentConfig, AgentPatch, Cadence, Create, Isolation, Run, RunStatus, ScheduleId, Status,
    Summary, Target, Update,
};

/// Failure of a schedule read or write on one authenticated holder.
#[derive(Debug, thiserror::Error)]
pub enum ScheduleError {
    /// Connection, timeout or typed daemon RPC refusal from the transport.
    #[error(transparent)]
    Transport(#[from] PaseoError),
    /// Legacy payload-level refusal, independent of the response slots.
    #[error("{0}")]
    Refused(String),
    /// Typed reply or request fields did not match the pinned protocol.
    #[error("Invalid schedule message: {0}")]
    Message(#[from] serde_json::Error),
    /// Success omitted the schedule or returned another schedule's key.
    #[error("The daemon returned an unexpected schedule. Refresh the list before retrying.")]
    UnexpectedSchedule,
}

impl ScheduleError {
    /// A write may have reached the daemon without an authoritative receipt.
    #[must_use]
    pub const fn outcome_unknown(&self) -> bool {
        matches!(
            self,
            Self::Transport(
                PaseoError::RequestTimeout | PaseoError::OutcomeUnknown | PaseoError::Protocol
            ) | Self::UnexpectedSchedule
                | Self::Message(_)
        )
    }
}

/// Schedule RPC handle pinned to a single authenticated connection generation.
#[derive(Clone)]
pub struct ScheduleClient {
    client: PaseoClient,
    generation: PaseoGeneration,
}

impl std::fmt::Debug for ScheduleClient {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ScheduleClient")
            .field("generation", &self.generation)
            .finish_non_exhaustive()
    }
}

#[derive(Deserialize)]
struct Envelope {
    payload: serde_json::Value,
}

#[derive(Deserialize)]
struct Refusal {
    error: Option<String>,
}

#[derive(Deserialize)]
struct ScheduleReply<T> {
    schedule: Option<T>,
}

#[derive(Serialize)]
struct Id<'a> {
    #[serde(rename = "scheduleId")]
    schedule_id: &'a ScheduleId,
}

#[derive(Serialize)]
struct UpdateFields<'a> {
    #[serde(flatten)]
    id: Id<'a>,
    #[serde(flatten)]
    patch: &'a Update,
}

impl ScheduleClient {
    /// Hold the caller's authenticated generation for all subsequent sends.
    #[must_use]
    pub const fn new(client: PaseoClient, generation: PaseoGeneration) -> Self {
        Self { client, generation }
    }

    async fn call<T: DeserializeOwned>(
        &self,
        method: &str,
        fields: impl Serialize,
    ) -> Result<T, ScheduleError> {
        let mut message = serde_json::to_value(fields)?;
        let Some(object) = message.as_object_mut() else {
            return Err(ScheduleError::UnexpectedSchedule);
        };
        drop(object.insert("type".to_owned(), method.into()));
        let answer = self
            .client
            .request_on(self.generation, message, &format!("{method}/response"))
            .await?;
        let envelope: Envelope = serde_json::from_value(answer)?;
        let refusal = Refusal::deserialize(&envelope.payload)?;
        if let Some(error) = refusal.error {
            return Err(ScheduleError::Refused(error));
        }
        Ok(serde_json::from_value(envelope.payload)?)
    }

    /// List schedules held by this daemon.
    ///
    /// # Errors
    /// Returns transport, daemon or response validation failures.
    pub async fn list(&self) -> Result<Vec<Summary>, ScheduleError> {
        #[derive(Deserialize)]
        struct List {
            schedules: Vec<Summary>,
        }
        let reply: List = self.call("schedule/list", serde_json::json!({})).await?;
        Ok(reply.schedules)
    }

    /// Read the current definition and retained history from the same holder.
    ///
    /// # Errors
    /// Returns transport, daemon or response validation failures.
    pub async fn inspect(&self, id: &ScheduleId) -> Result<(Summary, Vec<Run>), ScheduleError> {
        let reply: ScheduleReply<Detail> = self
            .call("schedule/inspect", Id { schedule_id: id })
            .await?;
        let detail = reply.schedule.ok_or(ScheduleError::UnexpectedSchedule)?;
        Ok((same_schedule(id, detail.summary)?, detail.runs))
    }

    /// Read all run records exactly as the daemon persisted them.
    ///
    /// # Errors
    /// Returns transport, daemon or response validation failures.
    pub async fn logs(&self, id: &ScheduleId) -> Result<Vec<Run>, ScheduleError> {
        #[derive(Deserialize)]
        struct Logs {
            runs: Vec<Run>,
        }
        let reply: Logs = self.call("schedule/logs", Id { schedule_id: id }).await?;
        Ok(reply.runs)
    }

    /// Create a schedule and return its authoritative summary.
    ///
    /// # Errors
    /// Returns transport, daemon or response validation failures.
    pub async fn create(&self, definition: &Create) -> Result<Summary, ScheduleError> {
        let reply: ScheduleReply<Summary> = self.call("schedule/create", definition).await?;
        reply.schedule.ok_or(ScheduleError::UnexpectedSchedule)
    }

    /// Update only supplied fields and verify the receipt's schedule identity.
    ///
    /// # Errors
    /// Returns transport, daemon or response validation failures.
    pub async fn update(&self, id: &ScheduleId, patch: &Update) -> Result<Summary, ScheduleError> {
        let reply: ScheduleReply<Detail> = self
            .call(
                "schedule/update",
                UpdateFields {
                    id: Id { schedule_id: id },
                    patch,
                },
            )
            .await?;
        same_schedule(
            id,
            reply
                .schedule
                .ok_or(ScheduleError::UnexpectedSchedule)?
                .summary,
        )
    }

    /// Suspend a schedule on its own daemon.
    ///
    /// # Errors
    /// Returns transport, daemon or response validation failures.
    pub async fn pause(&self, id: &ScheduleId) -> Result<Summary, ScheduleError> {
        self.set_status("schedule/pause", id).await
    }

    /// Restore a paused schedule to active.
    ///
    /// # Errors
    /// Returns transport, daemon or response validation failures.
    pub async fn resume(&self, id: &ScheduleId) -> Result<Summary, ScheduleError> {
        self.set_status("schedule/resume", id).await
    }

    async fn set_status(&self, method: &str, id: &ScheduleId) -> Result<Summary, ScheduleError> {
        let reply: ScheduleReply<Summary> = self.call(method, Id { schedule_id: id }).await?;
        same_schedule(id, reply.schedule.ok_or(ScheduleError::UnexpectedSchedule)?)
    }
}

fn same_schedule(id: &ScheduleId, summary: Summary) -> Result<Summary, ScheduleError> {
    if summary.id == *id {
        Ok(summary)
    } else {
        Err(ScheduleError::UnexpectedSchedule)
    }
}

#[cfg(test)]
mod tests;
