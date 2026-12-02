//! Which protocol version a call needs, past its method's: a field added
//! later makes the call need that later version.

use crate::agent::ContentBlock;
use crate::agents::HarnessRef;
use crate::node::ProtocolVersion;
use crate::prompt_context::context_since;
use crate::session::{SessionInput, SessionMode};
use crate::terminal::TerminalInput;
use crate::title::SessionTitle;

use super::Call;

mod queue;
mod settings;
mod templates;

impl Call {
    /// The assigned requirement for admission: [`Call::since`]. A feature
    /// awaiting a protocol number returns `None`; senders must refuse it
    /// rather than manufacture a version. Fleet envelopes take the inner
    /// call's requirement as well as their own.
    #[must_use]
    pub fn required_protocol(&self) -> Option<ProtocolVersion> {
        self.since()
    }

    /// The protocol version this call needs: its method's, or a later one
    /// when it uses a field added since or wraps a newer inner call; None
    /// when its method's number, or an inner call's, is pending. Every
    /// hop must decode the full typed call. A node that predates a field would
    /// ignore it silently (and, say, start a session with the wrong profile
    /// or invite a device with more scopes than asked), so the client checks
    /// this before sending. A request that gains a field adds a line here.
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "one arm per method, listed so that a new method must decide whether a \
                  field of it needs a later version; the list is the point"
    )]
    pub fn since(&self) -> Option<ProtocolVersion> {
        let method = self.method().since()?;
        let fields = match self {
            // Every hop decodes the typed inner call. It must know its
            // method and fields too; an older hop could otherwise drop a
            // newer field before the target sees it (ADR 0044), as a
            // protocol-18 home would drop `session.create`'s
            // `side_question_of` and start a plain session (ADR 0045; N5,
            // N3, N2 and N1 each added this rule, merged here as one).
            Self::Forward(request) => Some(request.call.since()?.get()),
            Self::Relay(request) => Some(request.call.since()?.get()),
            Self::Deliver(request) => Some(request.call.since()?.get()),
            Self::JoinFleet(request) => request.grant.iter().map(|scope| scope.since().get()).max(),
            // Options chosen at creation and a title came in 9: an older
            // node would start the session in the agent's default mode (a
            // permissions mode the caller did not ask for) and unnamed.
            Self::CreateSession(request) => {
                let spec = &request.spec;
                let chooses = match &spec.mode {
                    SessionMode::Structured { options, .. } => !options.is_empty(),
                    SessionMode::Terminal { .. } => false,
                };
                let fields = if spec.side_question_of.is_some() {
                    Some(19)
                } else if spec.place.is_some() {
                    // A place came in 10: an older node would start the
                    // session in its home folder instead.
                    Some(10)
                } else if chooses || spec.title.is_some() {
                    Some(9)
                } else {
                    spec.profile.as_ref().map(|_| 5)
                };
                // An added agent came in 11 (ADR 0032): an older node
                // cannot decode it.
                fields.max(added(Some(&spec.harness)))
            }
            Self::ListSessions(request) => match request.selection() {
                Some(_) => Some(crate::lifecycle_version::SINCE?.get()),
                None => None,
            },
            Self::HarnessOptions(request) => added(Some(&request.harness)),
            // A ranked listing (ADR 0109): an older node would ignore
            // `limit` and `query` and answer the agent's first page
            // unfiltered, without prompts, as if nothing matched less.
            Self::GetAgentHistory(request) => {
                if request.is_ranked() {
                    Some(crate::history::RANKED_HISTORY_PROTOCOL?.get())
                } else {
                    None
                }
            }
            Self::ListProfiles(request) => added(request.harness.as_ref()),
            // `scopes` came in 5; a scope newer than that needs its own
            // version, or an older node would refuse the name it lacks.
            Self::InviteDevice(request) => request.scopes.as_ref().map(|scopes| {
                scopes
                    .iter()
                    .map(|scope| scope.since().get())
                    .fold(5, u32::max)
            }),
            Self::AddProject(request) => {
                if request.exact_node.is_some() {
                    Some(crate::registry::OPEN_PROJECT_WORKSPACE_PROTOCOL?.get())
                } else {
                    None
                }
            }
            Self::ReadEvents(request) => request.wait.map(|_| 6),
            Self::ReportPushPresence(request) => {
                let terminal = match request.focus {
                    crate::push::PushFocus::Terminal { .. } => true,
                    crate::push::PushFocus::Session { .. }
                    | crate::push::PushFocus::Elsewhere
                    | crate::push::PushFocus::Background => false,
                };
                if terminal || request.idle_age.is_some() || !request.notifies {
                    Some(crate::notifications::ATTENTION_NOTIFICATIONS_PROTOCOL?.get())
                } else {
                    None
                }
            }
            // `notify` came in 11: an older node would deliver the prompt
            // and never tell anyone.
            // A context or review block came with ADR 0124's protocol.
            Self::PromptSession(request) => request
                .notify
                .then_some(11)
                .max(context_since(&request.content).ok()?),
            Self::ChangeQueue(request) => Some(queue::required(&request.change, method)?),
            // An answer to a question, and a prompt naming an attachment,
            // came in 10: an older node cannot decode either.
            Self::SendInput(request) => match &request.input {
                SessionInput::AnswerQuestion { .. } => Some(10),
                SessionInput::Prompt { content } => content
                    .iter()
                    .any(|block| matches!(block, ContentBlock::Attachment { .. }))
                    .then_some(10)
                    .max(context_since(content).ok()?),
                // A cancel naming its turn: an older node would cancel
                // whatever runs, the next queued prompt included.
                SessionInput::CancelTurn { turn } => turn.map(|_| 10),
                // A resize naming its intent (ADR 0116): an older node would
                // apply another client's update as a claim.
                SessionInput::Terminal {
                    input:
                        TerminalInput::Resize {
                            intent: Some(_), ..
                        },
                } => Some(crate::terminals::SHARED_TERMINALS_PROTOCOL?.get()),
                SessionInput::Terminal { .. } | SessionInput::AnswerPermission { .. } => None,
            },
            // A long poll on the list (ADR 0116): an older node answers at
            // once, so a client asking again on every answer would spin.
            Self::ListTerminals(request) => {
                let polls = if request.changed_from.is_some() {
                    Some(crate::terminals::SHARED_TERMINALS_PROTOCOL?.get())
                } else {
                    None
                };
                // A workspace place (ADR 0121): an older node cannot decode it.
                let placed = if request
                    .place
                    .as_ref()
                    .is_some_and(crate::terminals::TerminalPlace::is_workspace_place)
                {
                    Some(crate::terminals::WORKSPACE_TERMINALS_PROTOCOL?.get())
                } else {
                    None
                };
                polls.max(placed)
            }
            // As the list's place above. A profile (ADR 0117): an older
            // node would drop it and start its shell instead.
            Self::CreateTerminal(request) => {
                let placed = if request.place.is_workspace_place() {
                    Some(crate::terminals::WORKSPACE_TERMINALS_PROTOCOL?.get())
                } else {
                    None
                };
                let profile = match request.profile {
                    Some(_) => Some(crate::terminal_profiles::TERMINAL_PROFILES_PROTOCOL?.get()),
                    None => None,
                };
                placed.max(profile)
            }
            // Ending a worktree's terminals with it (ADR 0121): an older
            // node would ignore the acknowledgement and refuse the removal.
            Self::RemoveWorktree(request) => {
                if request.end_terminals {
                    Some(crate::terminals::WORKSPACE_TERMINALS_PROTOCOL?.get())
                } else {
                    None
                }
            }
            // As a terminal-mode session's resize above.
            Self::SendTerminal(request) => match &request.input {
                TerminalInput::Resize {
                    intent: Some(_), ..
                } => Some(crate::terminals::SHARED_TERMINALS_PROTOCOL?.get()),
                TerminalInput::Resize { intent: None, .. } | TerminalInput::Data { .. } => None,
            },
            Self::SetNodeSettings(request) => return settings::since(request, method),
            Self::GetNodeSettings(request) => {
                if request.include_restart_recovery {
                    Some(crate::restart::RESTART_RECOVERY_PROTOCOL?.get())
                } else {
                    None
                }
            }
            Self::WriteFile(request) => match request.expect {
                crate::workspace::WriteExpect::Content { .. } => Some(11),
                crate::workspace::WriteExpect::Absent | crate::workspace::WriteExpect::Any => None,
            },
            Self::CreatePrompt(request) => templates::related_session(request.session.as_deref()),
            Self::UpdatePrompt(request) => templates::related_session(request.session.as_deref()),
            Self::CreateSchedule(request) => Some(templates::schedule_target(
                &request.definition.target,
                method,
            )?),
            Self::ListRuns(request) => {
                if request.output_for.is_some() {
                    Some(crate::automation::SCHEDULE_RUN_OUTPUT_PROTOCOL?.get())
                } else {
                    None
                }
            }
            Self::UpdateSchedule(request) => Some(templates::schedule_target(
                &request.definition.target,
                method,
            )?),
            Self::ListWorkspaceScripts(_)
            | Self::StartWorkspaceScript(_)
            | Self::StopWorkspaceScript(_)
            | Self::RestartWorkspaceScript(_)
            | Self::SubmitPrompt(_)
            | Self::ObservePromptReceipt(_)
            | Self::StartChangeWatch(_)
            | Self::StopOwnChangeWatch(_)
            | Self::ListBackgroundWork(_)
            | Self::StopBackgroundWork(_)
            | Self::GetWorkspaceServiceEnv(_)
            | Self::GetServiceSettings(_)
            | Self::SetServiceGateway(_)
            | Self::SetServiceExposure(_)
            | Self::OpenSideQuestion(_)
            | Self::PromptSideQuestion(_)
            | Self::ResetSideQuestion(_)
            | Self::NodeInfo(_)
            | Self::ListHarnesses(_)
            | Self::GetSession(_)
            | Self::KillSession(_)
            | Self::Subscribe(_)
            | Self::Unsubscribe(_)
            | Self::StopNode(_)
            | Self::GetDeviceSelf(_)
            | Self::ListDevices(_)
            | Self::RevokeDevice(_)
            | Self::ReloadProfiles(_)
            | Self::MoveProfile(_)
            | Self::GetManifest(_)
            | Self::ReadBlob(_)
            | Self::WatchFleet(_)
            | Self::ReportApplied(_)
            | Self::ListMembers(_)
            | Self::GrantHome(_)
            | Self::GetCallback(_)
            | Self::ForgetNode(_)
            | Self::ListPeers(_)
            | Self::ListNodes(_)
            | Self::ExportSession(_)
            | Self::ImportSession(_)
            | Self::ExportMemory(_)
            | Self::ImportMemory(_)
            | Self::ReadTransfer(_)
            | Self::CloseTransfer(_)
            | Self::SetSecret(_)
            | Self::ListSecrets(_)
            | Self::DeleteSecret(_)
            | Self::LspWorkspaceSymbols(_)
            | Self::LspDocumentSymbols(_)
            | Self::LspDefinition(_)
            | Self::LspReferences(_)
            | Self::LspHover(_)
            | Self::LspImplementations(_)
            | Self::LspTypeDefinition(_)
            | Self::LspIncomingCalls(_)
            | Self::LspOutgoingCalls(_)
            | Self::LspDiagnostics(_)
            | Self::CopySecret(_)
            | Self::ListModels(_)
            | Self::SessionOptions(_)
            | Self::SetSessionOption(_)
            | Self::RenameSession(_)
            | Self::GetConversation(_)
            | Self::ResumeSession(_)
            | Self::MarkSession(_)
            | Self::DeleteSession(_)
            | Self::BeginUpload(_)
            | Self::WriteUpload(_)
            | Self::FinishUpload(_)
            | Self::ReadAttachment(_)
            | Self::ReleaseWorkspaceAutomation(_)
            | Self::GetRegistry(_)
            | Self::ListWorkspaceLabels(_)
            | Self::AssignWorkspaceLabel(_)
            | Self::UpdateWorkspaceLabel(_)
            | Self::InspectWorkspaceLabelDelete(_)
            | Self::DeleteWorkspaceLabel(_)
            | Self::ListWorkspaces(_)
            | Self::GetWorkspace(_)
            | Self::OpenProjectWorkspace(_)
            | Self::CreateWorkspaceSession(_)
            | Self::RestoreWorkspace(_)
            | Self::RenameWorkspace(_)
            | Self::PinWorkspace(_)
            | Self::ListProjects(_)
            | Self::GetProject(_)
            | Self::CloneProject(_)
            | Self::InitProject(_)
            | Self::RemoveProject(_)
            | Self::ProjectCommands(_)
            | Self::ApproveCommands(_)
            | Self::ListWorktrees(_)
            | Self::CreateWorktree(_)
            | Self::SetupOutput(_)
            | Self::RunSetup(_)
            | Self::ListSnapshots(_)
            | Self::DropSnapshot(_)
            | Self::GitStatus(_)
            | Self::GitCompare(_)
            | Self::GitCompareFile(_)
            | Self::GitChanges(_)
            | Self::GitDiff(_)
            | Self::GitShow(_)
            | Self::GitBranches(_)
            | Self::GitLog(_)
            | Self::GitStashes(_)
            | Self::GitStage(_)
            | Self::GitUnstage(_)
            | Self::GitDiscard(_)
            | Self::GitCommit(_)
            | Self::GitFetch(_)
            | Self::GitPush(_)
            | Self::GitPull(_)
            | Self::GitSwitch(_)
            | Self::GitRenameBranch(_)
            | Self::GitStash(_)
            | Self::ListDir(_)
            | Self::InspectDirectory(_)
            | Self::ReadFileBytes(_)
            | Self::DuplicateFileEntry(_)
            | Self::ObserveFile(_)
            | Self::SuggestEntries(_)
            | Self::SuggestFolders(_)
            | Self::ProjectIcon(_)
            | Self::CreateProjectDirectory(_)
            | Self::ListPlugins(_)
            | Self::GetPluginLogs(_)
            | Self::InspectPlugin(_)
            | Self::InstallPlugin(_)
            | Self::EnablePlugin(_)
            | Self::DisablePlugin(_)
            | Self::ReloadPlugin(_)
            | Self::RemovePlugin(_)
            | Self::WatchPlugins(_)
            | Self::GetPluginCatalog(_)
            | Self::InvokePlugin(_)
            | Self::ReadPluginSettings(_)
            | Self::WritePluginSettings(_)
            | Self::ResetPluginSettings(_)
            | Self::ReadFile(_)
            | Self::CreateDir(_)
            | Self::RenamePath(_)
            | Self::DeletePath(_)
            | Self::FindFiles(_)
            | Self::SearchFiles(_)
            | Self::ForgeStatus(_)
            | Self::SearchRepositories(_)
            | Self::ListPullRequests(_)
            | Self::GetPullRequest(_)
            | Self::GetPullTimeline(_)
            | Self::GetCheckDetails(_)
            | Self::OpenPullRequest(_)
            | Self::MergePullRequest(_)
            | Self::SetFeedback(_)
            | Self::GetTerminal(_)
            | Self::ReadTerminal(_)
            | Self::SubscribeTerminal(_)
            | Self::RenameTerminal(_)
            | Self::KillTerminal(_)
            | Self::CloseTerminal(_)
            | Self::ListScripts(_)
            | Self::RunScript(_)
            | Self::RestartScript(_)
            | Self::ListPorts(_)
            | Self::ListAgents(_)
            | Self::AddAgent(_)
            | Self::RemoveAgent(_)
            | Self::GetAgentStatus(_)
            | Self::GetCatalogue(_)
            | Self::InstallAgent(_)
            | Self::ReadInstall(_)
            | Self::LeaveFleet(_)
            | Self::SyncFleet(_)
            | Self::GetFleetStatus(_)
            | Self::GetPublished(_)
            | Self::PreviewSchedule(_)
            | Self::ListSchedules(_)
            | Self::GetSchedule(_)
            | Self::UpdateScheduleCadence(_)
            | Self::PauseSchedule(_)
            | Self::ResumeSchedule(_)
            | Self::RunSchedule(_)
            | Self::DeleteSchedule(_)
            | Self::ListUsageReports(_)
            | Self::InspectUsageReport(_)
            | Self::SetUsageSourceLookup(_)
            | Self::GetUsageLimits(_)
            | Self::SetUsageLookup(_)
            | Self::QueryUsage(_)
            | Self::ListPrompts(_)
            | Self::DeletePrompt(_)
            | Self::ListInbox(_)
            | Self::GetInboxEntry(_)
            | Self::ReadInboxThrough(_)
            | Self::GetInboxAttention(_)
            | Self::ClaimNotification(_)
            | Self::ClearTerminalAttention(_)
            | Self::ReportTerminalActivity(_)
            | Self::MarkInbox(_)
            | Self::Diagnostics(_)
            | Self::GetAgentDiagnostic(_)
            | Self::ReadNodeLog(_)
            | Self::GetPushKey(_)
            | Self::SubscribePush(_)
            | Self::UnsubscribePush(_)
            | Self::SearchMessages(_)
            | Self::ParkSession(_)
            | Self::WakeSession(_)
            | Self::ReloadSession(_)
            | Self::GetSkillsStatus(_)
            | Self::ReconcileSkills(_)
            | Self::UninstallSkills(_)
            | Self::SaveSkillsSelection(_)
            | Self::ImportSkillsSelection(_)
            | Self::GetAppendSystemPrompt(_)
            | Self::ForkSession(_)
            | Self::RewindSession(_)
            | Self::DetachSession(_) => None,
        };
        let required = fields.map_or(method, |since| method.max(ProtocolVersion::new(since)));
        // A title longer than an older node decodes (TRACKER 801): it would
        // refuse the whole call, or, forwarded, fail the hop.
        let required = if self.carries_long_title() {
            required.max(crate::LONG_TITLES_PROTOCOL?)
        } else {
            required
        };
        templates::on(self).map_or(Some(required), |spec| {
            templates::required(required, spec, crate::lifecycle_version::SINCE)
        })
    }

    /// Whether this call asks a title longer than
    /// [`SessionTitle::LEGACY_MAX_CHARS`]: a session's (created, renamed,
    /// or in a saved prompt's or a schedule's template), a terminal's or a
    /// workspace's.
    fn carries_long_title(&self) -> bool {
        let long = |title: Option<&SessionTitle>| title.is_some_and(SessionTitle::is_long);
        if let Self::RenameSession(request) = self {
            return request.title.is_long();
        }
        if let Self::CreateTerminal(request) = self {
            return long(request.title.as_ref());
        }
        if let Self::RenameTerminal(request) = self {
            return request.title.is_long();
        }
        if let Self::RenameWorkspace(request) = self {
            return long(request.title.as_ref());
        }
        long(templates::on(self).and_then(|spec| spec.title.as_ref()))
    }
}

/// The version a call naming `harness` needs for it: 11 for an added agent.
fn added(harness: Option<&HarnessRef>) -> Option<u32> {
    harness
        .filter(|harness| harness.added().is_some())
        .map(|harness| harness.since().get())
}

#[cfg(test)]
mod requirement_tests {
    use crate::rpc::samples;
    use crate::{Deliver, Forward, Method, NodeId, RelayCall, Request as _};

    #[test]
    fn retained_schedule_output_is_opt_in_and_preserves_the_legacy_history_shape() {
        use crate::ProtocolVersion;
        use crate::automation::{ListRuns, SCHEDULE_RUN_OUTPUT_PROTOCOL};
        let schedule = crate::ScheduleId::random();
        let node = NodeId::random();
        let metadata = ListRuns::metadata(schedule);
        assert_eq!(
            ListRuns::for_peer(schedule, ProtocolVersion::new(52), node),
            metadata
        );
        assert_eq!(SCHEDULE_RUN_OUTPUT_PROTOCOL, Some(ProtocolVersion::new(53)));
        assert_eq!(
            metadata.into_call().required_protocol(),
            Method::ListRuns.since()
        );
        assert!(
            serde_json::to_value(metadata)
                .unwrap()
                .get("output_for")
                .is_none()
        );
        let selected = ListRuns {
            schedule,
            output_for: Some(node),
        };
        let call = selected.into_call();
        assert_eq!(call.required_protocol(), SCHEDULE_RUN_OUTPUT_PROTOCOL);
        assert_eq!(
            Forward {
                node,
                call: Box::new(call)
            }
            .into_call()
            .required_protocol(),
            SCHEDULE_RUN_OUTPUT_PROTOCOL
        );
    }

    #[test]
    fn explicit_schedule_isolation_keeps_its_requirement_through_every_hop() {
        use crate::automation::{
            AfterRun, Cadence, CatchUp, CreateSchedule, SCHEDULE_ISOLATION_PROTOCOL,
            ScheduleDefinition, ScheduleTarget, UpdateSchedule,
        };
        use crate::registry::WorkspaceIsolation;
        use crate::{HarnessKind, ScheduleId, SessionMode, SessionSpec};
        let definition = ScheduleDefinition {
            name: None,
            cadence: Cadence::Every {
                seconds: 3600.try_into().unwrap(),
                anchor: None,
            },
            target: ScheduleTarget::NewSession {
                spec: Box::new(SessionSpec::new(
                    HarnessKind::ClaudeCode,
                    SessionMode::Structured {
                        model: None,
                        resume: None,
                        options: Vec::new(),
                    },
                )),
                after: AfterRun::Archive,
                isolation: Some(WorkspaceIsolation::Local),
            },
            prompt: "test".parse().unwrap(),
            catch_up: CatchUp::Skip,
            max_runs: None,
            ends_at: None,
        };
        for request in [
            CreateSchedule {
                definition: definition.clone(),
                paused: false,
            }
            .into_call(),
            UpdateSchedule {
                schedule: ScheduleId::random(),
                revision: 0,
                definition,
            }
            .into_call(),
        ] {
            assert_eq!(request.required_protocol(), SCHEDULE_ISOLATION_PROTOCOL);
            for wrapper in [
                Forward {
                    node: NodeId::random(),
                    call: Box::new(request.clone()),
                }
                .into_call(),
                RelayCall {
                    node: NodeId::random(),
                    call: Box::new(request.clone()),
                    origin: samples::origin(),
                }
                .into_call(),
                Deliver {
                    call: Box::new(request.clone()),
                    origin: samples::origin(),
                }
                .into_call(),
            ] {
                assert_eq!(wrapper.required_protocol(), SCHEDULE_ISOLATION_PROTOCOL);
            }
        }
    }

    #[test]
    fn assigned_requests_and_every_envelope_keep_the_existing_requirement() {
        let mut failures = Vec::new();
        for &method in Method::ALL {
            let request = match samples::call(method) {
                Ok(request) => request,
                Err(error) => {
                    failures.push(format!("{method:?}: {error}"));
                    continue;
                }
            };
            assert_eq!(request.method(), method);
            let wrappers = [
                Forward {
                    node: NodeId::random(),
                    call: Box::new(request.clone()),
                }
                .into_call(),
                RelayCall {
                    node: NodeId::random(),
                    call: Box::new(request.clone()),
                    origin: samples::origin(),
                }
                .into_call(),
                Deliver {
                    call: Box::new(request.clone()),
                    origin: samples::origin(),
                }
                .into_call(),
            ];
            // A request needs what it says; an envelope needs both its own
            // method's number and its inner call's, and nothing when either
            // is pending (a pending method's row has no number to give).
            let inner = request.since();
            assert_eq!(request.required_protocol(), inner, "{method:?}");
            for call in wrappers {
                let expected = inner.zip(call.method().since()).map(|(i, own)| i.max(own));
                assert_eq!(
                    call.required_protocol(),
                    expected,
                    "{method:?} via {:?}",
                    call.method()
                );
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}

#[cfg(test)]
mod titles;
