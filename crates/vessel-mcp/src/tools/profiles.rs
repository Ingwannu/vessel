//! Read the launch profile selectors used by schedules on the same node.

use rmcp::model::{JsonObject, Tool};
use serde::Serialize;
use serde_json::json;
use vessel_proto::mcp::AddedId;
use vessel_proto::{HarnessRef, ListProfiles, ModelRouteName, ProfileName};

use super::{ToolError, VesselTools, text};

/// A schedule needs the profile's selector, not its environment metadata.
#[derive(Serialize)]
pub(super) struct Profile {
    name: ProfileName,
    #[serde(skip_serializing_if = "Option::is_none")]
    label: Option<String>,
    harness: HarnessRef,
    #[serde(skip_serializing_if = "Option::is_none")]
    model_route: Option<ModelRouteName>,
}

impl VesselTools {
    pub(super) async fn scheduling_profiles(
        &self,
        args: &JsonObject,
    ) -> Result<Vec<Profile>, ToolError> {
        let harness = text(args, "harness")?
            .map(str::parse)
            .transpose()
            .map_err(|error| ToolError::Arguments(format!("harness: {error}")))?;
        let profiles = self.client.call(ListProfiles { harness }).await?;
        Ok(profiles
            .into_iter()
            .map(|profile| Profile {
                name: profile.name,
                label: profile.label,
                harness: profile.harness,
                model_route: profile.model,
            })
            .collect())
    }
}

pub(super) fn tool() -> Tool {
    super::tool(
        AddedId::ListProfiles.as_str(),
        "List this node's configured launch profiles for a schedule.",
        json!({
            "harness": { "type": "string", "description": "Return profiles for this harness only." }
        }),
        &[],
    )
}
