//! Host-advertised terminal launchers and workspace-owned script operations.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::broadcast;

use super::super::transport::PaseoEvent;
use super::wire::{SubscriptionId, borrow_payload, payload};
use super::{Terminal, TerminalError, TerminalId, Terminals, Workspace, stream};

const PROMPT: &str = "{{{prompt}}}";

/// The opaque identity of an advertised terminal profile.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(transparent)]
pub struct ProfileId(String);

/// Only launch metadata advertised by the selected authenticated daemon.
#[derive(Clone, Deserialize)]
pub struct Profile {
    id: ProfileId,
    name: String,
    command: String,
    #[serde(default)]
    args: Vec<String>,
}

impl std::fmt::Debug for Profile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Profile").finish_non_exhaustive()
    }
}

impl Profile {
    /// Match a menu choice against the latest advertised collection.
    #[must_use]
    pub const fn id(&self) -> &ProfileId {
        &self.id
    }

    /// The name the host supplied for this launcher.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.name
    }

    fn argv(&self) -> (String, Vec<String>) {
        // This menu has no prompt field. Paseo drops a prompt-only argument,
        // including an assignment's entire value, and replaces inline markers.
        let args = self
            .args
            .iter()
            .filter(|arg| {
                arg.as_str() != PROMPT
                    && !arg
                        .split_once('=')
                        .is_some_and(|(option, value)| !option.is_empty() && value == PROMPT)
            })
            .map(|arg| arg.replace(PROMPT, ""))
            .collect();
        (self.command.replace(PROMPT, ""), args)
    }
}

/// The script key from the workspace's daemon-side declaration.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(transparent)]
pub struct ScriptName(String);

impl ScriptName {
    /// The name presented by the workspace script descriptor.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.0
    }
}

/// Lifecycle reported by the daemon that supervises the script process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScriptLifecycle {
    /// A launch is running.
    Running,
    /// No script process is running for this declaration.
    Stopped,
}

/// A managed script and its exact terminal, if the daemon retained one.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Script {
    #[serde(rename = "scriptName")]
    name: ScriptName,
    lifecycle: ScriptLifecycle,
    terminal_id: Option<TerminalId>,
    exit_code: Option<i32>,
}

impl Script {
    /// Identity used for workspace script operations.
    #[must_use]
    pub const fn name(&self) -> &ScriptName {
        &self.name
    }

    /// Whether the host currently supervises a running process.
    #[must_use]
    pub const fn lifecycle(&self) -> ScriptLifecycle {
        self.lifecycle
    }

    /// The host-issued terminal used for output.
    #[must_use]
    pub const fn terminal(&self) -> Option<&TerminalId> {
        self.terminal_id.as_ref()
    }

    /// The latest exit status when available.
    #[must_use]
    pub const fn exit_code(&self) -> Option<i32> {
        self.exit_code
    }
}

/// A user request to the daemon's workspace script supervisor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptAction {
    /// Launch the configured script.
    Run,
    /// Stop its current launch.
    Stop,
}

#[derive(Deserialize)]
struct ConfigReply {
    config: Config,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Config {
    #[serde(default)]
    terminal_profiles: Vec<Profile>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ScriptReply {
    workspace_id: String,
    script_name: Option<ScriptName>,
    script: Option<Script>,
    scripts: Option<Vec<Script>>,
    error: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CatalogSubscription {
    subscription_id: SubscriptionId,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ScriptNotice {
    workspace_id: String,
    subscription_id: Option<SubscriptionId>,
}

/// Which authoritative catalog must be read again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogChange {
    /// A daemon-side script lifecycle changed in the selected workspace.
    Scripts,
    /// Host configuration changed and can contain a new terminal profile list.
    Profiles,
}

/// An event observation scoped to a host connection and selected workspace.
#[derive(Debug)]
pub struct CatalogChanges {
    terminals: Terminals,
    workspace: Workspace,
    subscription: SubscriptionId,
    events: broadcast::Receiver<PaseoEvent>,
}

impl Terminals {
    /// Read the selected daemon's advertised terminal profiles in configured order.
    ///
    /// # Errors
    /// Reports authorization, transport or malformed-configuration errors.
    pub async fn profiles(&self) -> Result<Vec<Profile>, TerminalError> {
        let reply = self
            .client
            .request_on(
                self.generation,
                json!({"type": "get_daemon_config_request"}),
                "get_daemon_config_response",
            )
            .await?;
        Ok(payload::<ConfigReply>(reply)?.config.terminal_profiles)
    }

    /// Create a terminal with the same command and argv the advertised profile specifies.
    ///
    /// # Errors
    /// Reports transport or creation refusal.
    pub async fn create_profile(
        &self,
        workspace: &Workspace,
        profile: &Profile,
    ) -> Result<Terminal, TerminalError> {
        let (command, args) = profile.argv();
        if command.trim().is_empty() {
            return Err(TerminalError::Refused);
        }
        self.create_request(json!({
            "type": "create_terminal_request", "workspaceId": workspace.id(), "cwd": workspace.cwd(),
            "name": profile.label(), "command": command, "args": args,
        })).await
    }

    /// List only the configured scripts of the selected workspace.
    ///
    /// # Errors
    /// Reports transport refusal, unavailable scripts or a malformed response.
    pub async fn scripts(&self, workspace: &Workspace) -> Result<Vec<Script>, TerminalError> {
        let reply = self
            .client
            .request_on(
                self.generation,
                json!({"type": "workspace.script.list.request", "workspaceId": workspace.id()}),
                "workspace.script.list.response",
            )
            .await?;
        checked_scripts(reply, workspace)?
            .scripts
            .ok_or(TerminalError::Refused)
    }

    /// Run or stop a script through the daemon supervisor, preserving its lifecycle and terminal identity.
    ///
    /// # Errors
    /// Reports transport or operation refusal, or a mismatched response.
    pub async fn script(
        &self,
        workspace: &Workspace,
        name: &ScriptName,
        action: ScriptAction,
    ) -> Result<Script, TerminalError> {
        let (request, response) = match action {
            ScriptAction::Run => (
                "workspace.script.start.request",
                "workspace.script.start.response",
            ),
            ScriptAction::Stop => (
                "workspace.script.stop.request",
                "workspace.script.stop.response",
            ),
        };
        let reply = self
            .client
            .request_on(
                self.generation,
                json!({"type": request, "workspaceId": workspace.id(), "scriptName": name}),
                response,
            )
            .await?;
        let reply = checked_scripts(reply, workspace)?;
        reply
            .script
            .filter(|script| reply.script_name.as_ref() == Some(name) && script.name() == name)
            .ok_or(TerminalError::Refused)
    }

    /// Subscribe before reading initial script and profile catalogs to cover simultaneous changes.
    ///
    /// # Errors
    /// Returns an error when the daemon does not establish an owned event subscription.
    pub async fn catalog_changes(
        &self,
        workspace: Workspace,
    ) -> Result<CatalogChanges, TerminalError> {
        let events = self.client.subscribe();
        let receipt = self
            .client
            .request_on(
                self.generation,
                json!({
                    "type": "session.events.set_subscription.request",
                    "events": ["script_status_update", "status.daemon_config_changed"],
                    "notifications": false,
                }),
                "session.events.set_subscription.response",
            )
            .await?;
        let receipt: CatalogSubscription = payload(receipt)?;
        Ok(CatalogChanges {
            terminals: self.clone(),
            workspace,
            subscription: receipt.subscription_id,
            events,
        })
    }
}

impl CatalogChanges {
    /// Read the next invalidation for this generation.
    ///
    /// # Errors
    /// Reports stream lag, disconnect or malformed data.
    pub async fn next(&mut self) -> Result<CatalogChange, TerminalError> {
        loop {
            let event = self
                .events
                .recv()
                .await
                .map_err(|error| stream::receive_error(&error))?;
            let PaseoEvent::Session {
                generation,
                message,
            } = event
            else {
                continue;
            };
            if generation != self.terminals.generation {
                continue;
            }
            if let Some(change) = self.decode(&message)? {
                return Ok(change);
            }
        }
    }

    fn decode(&self, message: &Value) -> Result<Option<CatalogChange>, TerminalError> {
        // The topic is subscribed per generation. Match the workspace and
        // subscription on script pushes before using them to invalidate a list.
        Ok(match message.get("type").and_then(Value::as_str) {
            Some("script_status_update") => {
                let notice: ScriptNotice = borrow_payload(message)?;
                (notice.subscription_id.as_ref() == Some(&self.subscription)
                    && notice.workspace_id == self.workspace.id())
                .then_some(CatalogChange::Scripts)
            }
            Some("status")
                if message.pointer("/payload/status").and_then(Value::as_str)
                    == Some("daemon_config_changed") =>
            {
                Some(CatalogChange::Profiles)
            }
            _ => None,
        })
    }

    /// Release only this catalog observer, leaving other page event subscriptions alive.
    pub async fn release(self) {
        self.terminals.release(&self.subscription).await;
    }
}

fn checked_scripts(message: Value, workspace: &Workspace) -> Result<ScriptReply, TerminalError> {
    let reply: ScriptReply = payload(message)?;
    if reply.error.is_some() || reply.workspace_id != workspace.id() {
        return Err(TerminalError::Refused);
    }
    Ok(reply)
}

#[cfg(test)]
mod tests {
    use super::{Profile, Script, ScriptLifecycle};

    #[test]
    fn a_menu_profile_uses_paseos_empty_prompt_rules() {
        let profile: Profile = serde_json::from_str(
            r#"{
            "id":"42","name":"Fixture","command":"shell","args":[
                "--prompt={{{prompt}}}","{{{prompt}}}","before{{{prompt}}}after","--keep"
            ]
        }"#,
        )
        .expect("pinned terminal profile fixture");
        assert_eq!(
            profile.argv(),
            (
                "shell".to_owned(),
                vec!["beforeafter".to_owned(), "--keep".to_owned()]
            )
        );
    }

    #[test]
    fn stopped_script_can_keep_an_observable_terminal() {
        let script: Script = serde_json::from_str(
            r#"{
            "scriptName":"dev","lifecycle":"stopped","terminalId":"same-pty","exitCode":0
        }"#,
        )
        .expect("pinned workspace script fixture");
        assert_eq!(script.name().label(), "dev");
        assert_eq!(script.lifecycle(), ScriptLifecycle::Stopped);
        assert!(script.terminal().is_some());
        assert_eq!(script.exit_code(), Some(0));
    }
}
