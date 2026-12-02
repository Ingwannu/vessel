//! The bounded reply returned only by an authorized schedule history read.

use std::fmt;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::ProtocolVersion;

/// Negotiated floor for requesting and returning retained run output.
pub const SCHEDULE_RUN_OUTPUT_PROTOCOL: Option<ProtocolVersion> = Some(ProtocolVersion::new(53));

/// Whether the negotiated route can carry retained schedule output.
#[must_use]
pub fn serves_schedule_run_output(protocol: ProtocolVersion) -> bool {
    SCHEDULE_RUN_OUTPUT_PROTOCOL.is_some_and(|floor| protocol >= floor)
}

/// One attributable, checked reply. Its contents are never in debug output.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(type = "string"))]
pub struct RunOutput(Arc<str>);

impl RunOutput {
    /// Maximum retained reply size. An oversized reply is withheld whole.
    pub const MAX_BYTES: usize = 4_096;

    /// Borrow the text for an authorized renderer.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for RunOutput {
    type Error = InvalidRunOutput;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.len() <= Self::MAX_BYTES
            && !value.trim().is_empty()
            && !value
                .chars()
                .any(|ch| ch.is_control() && !matches!(ch, '\n' | '\t'))
        {
            Ok(Self(Arc::from(value)))
        } else {
            Err(InvalidRunOutput)
        }
    }
}

impl From<RunOutput> for String {
    fn from(value: RunOutput) -> Self {
        value.0.to_string()
    }
}

impl fmt::Debug for RunOutput {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("RunOutput([redacted])")
    }
}

/// The reply was blank, too large or contained non-text controls.
#[derive(Debug, Clone, Copy, thiserror::Error)]
#[error("invalid schedule output, maximum {limit} bytes of plain text", limit = RunOutput::MAX_BYTES)]
pub struct InvalidRunOutput;
