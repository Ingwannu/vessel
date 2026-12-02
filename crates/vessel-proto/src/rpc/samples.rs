//! Typed request fixtures shared by admission tests. The exhaustive method
//! match makes every new registered method supply a decodable sample.

use super::{Call, Method};
use serde_json::json;

/// Decode fictional wire inputs here so tests elsewhere carry only typed calls.
#[expect(
    clippy::too_many_lines,
    reason = "one sample per method makes missing fixtures a compile error"
)]
pub(crate) fn call(method: Method) -> Result<Call, serde_json::Error> {
    let id = crate::SessionId::random();
    let hash = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    let root = json!({"kind":"project","project":id});
    let place = root.clone();
    let workspace = json!({"root":"/fixture","language":"rust"});
    let cadence = json!({"kind":"cron","expr":"* * * * *","zone":"UTC"});
    let definition =
        json!({"cadence":cadence,"target":{"kind":"session","session":id},"prompt":"sample"});
    let params = match method {
        Method::SubmitPrompt | Method::ObservePromptReceipt => {
            let prompt = json!({
                "session": id,
                "message": "fixture-prompt",
                "content": [{"type": "text", "text": "synthetic prompt"}],
                "delivery": "start",
            });
            if method == Method::ObservePromptReceipt {
                json!({"request": prompt})
            } else {
                prompt
            }
        }
        Method::ListWorkspaceScripts => {
            json!({"workspace":crate::WorkspaceId::random(),"query":{"kind":"initial"}})
        }
        Method::StartWorkspaceScript | Method::RestartWorkspaceScript => {
            json!({"target":{"workspace":crate::WorkspaceId::random(),"script":"sample"},"snapshot":crate::workspace_services::ServiceSnapshotId::random(),"definition":hash})
        }
        Method::StopWorkspaceScript | Method::GetWorkspaceServiceEnv => {
            json!({"target":{"workspace":crate::WorkspaceId::random(),"script":"sample"},"snapshot":crate::workspace_services::ServiceSnapshotId::random()})
        }
        Method::SetServiceGateway => json!({"expected":null,"gateway":{"kind":"local_only"}}),
        Method::SetServiceExposure => {
            json!({"target":{"workspace":crate::WorkspaceId::random(),"script":"sample"},"expected":null,"change":{"kind":"private"}})
        }
        Method::NodeInfo
        | Method::ListHarnesses
        | Method::ListSessions
        | Method::ListDevices
        | Method::ReloadProfiles
        | Method::GetManifest
        | Method::ListMembers
        | Method::ListPeers
        | Method::ListNodes
        | Method::ListSecrets
        | Method::ListModels
        | Method::GetPushKey
        | Method::UnsubscribePush => json!(null),
        Method::GetSession
        | Method::OpenSideQuestion
        | Method::KillSession
        | Method::MoveProfile
        | Method::ExportSession
        | Method::SessionOptions
        | Method::GetConversation
        | Method::ResumeSession
        | Method::DetachSession
        | Method::DeleteSession
        | Method::GetPullRequest
        | Method::GetPullTimeline
        | Method::ListBackgroundWork
        | Method::ParkSession
        | Method::WakeSession
        | Method::ReloadSession
        | Method::ForkSession => json!({"session": id}),
        Method::CreateSession => json!({"spec":{"harness":"codex","mode":"structured"}}),
        Method::PromptSideQuestion => json!({"session":id,"question":"sample"}),
        Method::ResetSideQuestion => json!({"session":id,"side":id}),
        Method::SendInput => json!({"session":id,"input":{"type":"cancel_turn"}}),
        Method::ReadEvents => json!({"session":id,"from":0,"limit":1}),
        Method::Subscribe => json!({"session":id,"from":0}),
        Method::Unsubscribe => json!({"subscription":crate::SubscriptionId::new(1)}),
        Method::StopNode => json!({"when":"now"}),
        Method::InviteDevice => json!({"ttl_secs":1}),
        Method::GetDeviceSelf
        | Method::GetServiceSettings
        | Method::ListProfiles
        | Method::LeaveFleet
        | Method::SyncFleet
        | Method::GetFleetStatus
        | Method::GetPublished
        | Method::ExportMemory
        | Method::GetRegistry
        | Method::ListWorkspaces
        | Method::ListProjects
        | Method::ListWorktrees
        | Method::ForgeStatus
        | Method::ListPullRequests
        | Method::ListTerminals
        | Method::ListPorts
        | Method::ListAgents
        | Method::GetAgentStatus
        | Method::GetCatalogue
        | Method::ListSchedules
        | Method::ListPrompts
        | Method::GetSkillsStatus
        | Method::ReconcileSkills
        | Method::UninstallSkills
        | Method::GetNodeSettings
        | Method::SetNodeSettings
        | Method::GetAppendSystemPrompt
        | Method::ListInbox
        | Method::Diagnostics
        | Method::ReadNodeLog
        | Method::ListPlugins
        | Method::GetPluginCatalog
        | Method::ListWorkspaceLabels => json!({}),
        Method::GetPluginLogs
        | Method::EnablePlugin
        | Method::DisablePlugin
        | Method::ReloadPlugin
        | Method::RemovePlugin => json!({"plugin":"sample"}),
        Method::InspectPlugin => json!({"path":"/fixture/plugin"}),
        Method::InstallPlugin => json!({"source":"/fixture/plugin","id":"sample"}),
        Method::ReadPluginSettings => json!({"plugin":"sample","settings":"display"}),
        Method::WritePluginSettings => json!({
            "plugin": "sample",
            "settings": "display",
            "revision": "missing",
            "values": {"size": 3},
        }),
        Method::ResetPluginSettings => {
            json!({"plugin":"sample","settings":"display","revision":"missing"})
        }
        Method::InvokePlugin => json!({
            "plugin": "sample",
            "generation": id,
            "method": "sample.read",
            "input": {"query": "x"},
            "context": {"kind": "global"},
        }),
        Method::GetAgentDiagnostic => json!({"agent":"codex"}),
        Method::AssignWorkspaceLabel => {
            json!({"workspace":id,"label":{"name":"Ready","color":"violet"},"assignment":"assigned"})
        }
        Method::UpdateWorkspaceLabel => json!({"name":"Ready","color":"sky"}),
        Method::InspectWorkspaceLabelDelete | Method::DeleteWorkspaceLabel => {
            json!({"name":"Ready"})
        }
        Method::SaveSkillsSelection | Method::ImportSkillsSelection => {
            json!({"selection":{"mode":"all"}})
        }
        Method::RevokeDevice => json!({"device":id}),
        Method::ReadBlob => json!({"hash":hash}),
        Method::WatchFleet | Method::WatchPlugins => json!({"after":0}),
        Method::ReportApplied => json!({"generation":0}),
        Method::JoinFleet => json!({"link":pairing_link(),"grant":[]}),
        Method::Forward => json!({"node":id,"call":{"method":"node.info","params":null}}),
        Method::Relay => {
            json!({"node":id,"call":{"method":"node.info","params":null},"origin":origin()})
        }
        Method::Deliver => json!({"call":{"method":"node.info","params":null},"origin":origin()}),
        Method::GrantHome => json!({"link":pairing_link()}),
        Method::GetCallback => {
            json!({"node":id,"key":crate::NodePublicKey::from_bytes(Default::default())})
        }
        Method::ForgetNode => json!({"node":id}),
        Method::ImportSession => json!({"from":{"node":id,"session":id}}),
        Method::ImportMemory => json!({"from":{"node":id}}),
        Method::ReadTransfer => json!({"transfer":id,"hash":hash}),
        Method::CloseTransfer => json!({"transfer":id}),
        Method::SetSecret => json!({"name":"sample","value":"fictional fixture"}),
        Method::DeleteSecret | Method::RemoveAgent => json!({"name":"sample"}),
        Method::CopySecret => json!({"name":"sample","to":id}),
        Method::LspWorkspaceSymbols => json!({"workspace":workspace,"query":"sample"}),
        Method::LspDocumentSymbols | Method::LspDiagnostics => {
            json!({"workspace":workspace,"file":"sample.rs"})
        }
        Method::LspDefinition
        | Method::LspReferences
        | Method::LspHover
        | Method::LspImplementations
        | Method::LspTypeDefinition
        | Method::LspIncomingCalls
        | Method::LspOutgoingCalls => {
            json!({"workspace":workspace,"file":"sample.rs","position":{"line":1,"column":1}})
        }
        Method::HarnessOptions | Method::GetAgentHistory => json!({"harness":"codex"}),
        Method::SetSessionOption => {
            json!({"session":id,"choice":{"id":"sample","kind":"toggle","on":true}})
        }
        Method::RenameSession | Method::OpenPullRequest => json!({"session":id,"title":"sample"}),
        Method::PromptSession => json!({"session":id,"content":[],"delivery":"start"}),
        Method::ChangeQueue => json!({"session":id,"change":"hold"}),
        Method::MarkSession => json!({"session":id,"mark":"pin"}),
        Method::BeginUpload => {
            json!({"session":id,"name":"sample.txt","mime":"text/plain","size":1})
        }
        Method::WriteUpload => json!({"upload":id,"offset":0,"data":"eA=="}),
        Method::FinishUpload => json!({"upload":id}),
        Method::ReadAttachment => json!({"session":id,"attachment":id,"offset":0}),
        Method::GetWorkspace | Method::RenameWorkspace => json!({"workspace":id}),
        Method::ReleaseWorkspaceAutomation => {
            json!({"workspace":id,"expected":0,"source":{"kind":"change_request","number":1,"head_repository":{"kind":"github","host":"github.com","path":"sample/project"}}})
        }
        Method::OpenProjectWorkspace => json!({"node":crate::NodeId::random(),"path":"/fixture"}),
        Method::CreateWorkspaceSession => {
            json!({"node":crate::NodeId::random(),"workspace":id,"expected":2,
                "root":{"kind":"project","project":id},"spec":{"harness":"codex","mode":"structured"}})
        }
        Method::RestoreWorkspace => {
            json!({"node":crate::NodeId::random(),"workspace":id,"expected":2})
        }
        Method::PinWorkspace => json!({"workspace":id,"pin":"unpinned"}),
        Method::GetProject
        | Method::RemoveProject
        | Method::ProjectCommands
        | Method::ProjectIcon
        | Method::ListSnapshots => json!({"project":id}),
        Method::AddProject | Method::InitProject => json!({"path":"/fixture"}),
        Method::CloneProject => {
            json!({"url":"https://example.invalid/sample.git","parent":"/fixture"})
        }
        Method::ApproveCommands => json!({"project":id,"digest":hash,"approved":true}),
        Method::CreateWorktree => json!({"project":id,"branch":{"kind":"new"}}),
        Method::SetupOutput | Method::RunSetup | Method::RemoveWorktree => json!({"worktree":id}),
        Method::DropSnapshot => json!({"project":id,"worktree":id}),
        Method::GitStatus
        | Method::GitBranches
        | Method::GitLog
        | Method::GitStashes
        | Method::GitFetch
        | Method::GitPush
        | Method::GitPull
        | Method::ListDir => json!({"root":root}),
        Method::GitCompare => {
            json!({"root":root,"comparison":{"kind":"committed"},"whitespace":"show"})
        }
        Method::GitCompareFile => {
            json!({"query":{"root":root,"comparison":{"kind":"all"}},"path":"sample.rs"})
        }
        Method::GitChanges => json!({"root":root,"scope":{"kind":"unstaged"}}),
        Method::GitDiff => json!({"root":root,"scope":{"kind":"unstaged"},"path":"sample.rs"}),
        Method::GitShow => {
            json!({"root":root,"at":{"kind":"ref","name":"HEAD"},"path":"sample.rs"})
        }
        Method::GitStage | Method::GitUnstage | Method::GitDiscard => {
            json!({"root":root,"paths":{"kind":"all"}})
        }
        Method::GitCommit => json!({"root":root,"message":"sample"}),
        Method::GitSwitch => json!({"root":root,"branch":"sample"}),
        Method::GitRenameBranch => json!({"root":root,"to":"sample"}),
        Method::GitStash => json!({"root":root,"action":{"kind":"save"}}),
        Method::ReadFile | Method::CreateDir | Method::DeletePath => {
            json!({"root":root,"path":"sample.rs"})
        }
        Method::ReadFileBytes => {
            json!({"root":root,"path":"sample.bin","offset":0,"expected":null})
        }
        Method::DuplicateFileEntry => json!({"root":root,"path":"sample.rs"}),
        Method::ObserveFile => json!({"root":root,"path":"sample.rs","after":null}),
        Method::InspectDirectory => json!({"root":root,"directory":"","ignored":"include"}),
        Method::SuggestFolders => json!({"query":"code"}),
        Method::CreateProjectDirectory => json!({"parent":"/fixture","name":"sample"}),
        Method::SearchRepositories => json!({"query":"vessel","limit":30}),
        Method::GetCheckDetails => json!({"session": id, "run": 42}),
        Method::StartChangeWatch | Method::StopOwnChangeWatch => {
            json!({"url":"https://github.com/owner/repo/pull/1"})
        }
        Method::StopBackgroundWork => json!({"session": id, "watch": id}),
        Method::SuggestEntries => {
            json!({"root":root,"directory":"","query":"","kinds":"both","matching":"fuzzy","limit":null})
        }
        Method::WriteFile => {
            json!({"root":root,"path":"sample.rs","text":"sample","expect":{"kind":"any"}})
        }
        Method::RenamePath => json!({"root":root,"from":"sample.rs","to":"renamed.rs"}),
        Method::FindFiles | Method::SearchFiles => json!({"root":root,"query":"sample"}),
        Method::MergePullRequest => {
            json!({"session":id,"number":1,"method":"merge","head":"0123456789abcdef0123456789abcdef01234567"})
        }
        Method::SetFeedback => json!({"session":id,"enabled":true}),
        Method::CreateTerminal | Method::ListScripts => json!({"place":place}),
        Method::GetTerminal
        | Method::KillTerminal
        | Method::CloseTerminal
        | Method::RestartScript => json!({"terminal":id}),
        Method::ReadTerminal => json!({"terminal":id,"from":0,"limit":1}),
        Method::SubscribeTerminal => json!({"terminal":id,"from":0}),
        Method::SendTerminal => {
            json!({"terminal":id,"input":crate::TerminalInput::Resize{size:crate::TerminalSize::default(),intent:None}})
        }
        Method::RenameTerminal => json!({"terminal":id,"title":"sample"}),
        Method::RunScript => json!({"place":place,"script":"sample"}),
        Method::AddAgent => {
            json!({"name":"sample","agent":{"from":"registry","id":"sample","version":"1.0.0"}})
        }
        Method::InstallAgent => json!({"agent":"codex","part":"harness"}),
        Method::ReadInstall => json!({"job":id}),
        Method::QueryUsage => json!({"scope":{"kind":"machine"},"period":"day"}),
        Method::PreviewSchedule => json!({"cadence":cadence}),
        Method::GetSchedule
        | Method::PauseSchedule
        | Method::ResumeSchedule
        | Method::RunSchedule
        | Method::DeleteSchedule
        | Method::ListRuns => json!({"schedule":id}),
        Method::CreateSchedule => json!({"definition":definition}),
        Method::UpdateSchedule => json!({"schedule":id,"revision":1,"definition":definition}),
        Method::UpdateScheduleCadence => json!({"schedule":id,"revision":1,"cadence":cadence}),
        Method::CreatePrompt => json!({"name":"sample","text":"sample"}),
        Method::UpdatePrompt => json!({"prompt":id,"revision":1,"name":"sample","text":"sample"}),
        Method::DeletePrompt => json!({"prompt":id}),
        Method::SearchMessages => json!({"query":"sample"}),
        Method::RewindSession => json!({"session":id,"after":0}),
        Method::SubscribePush => json!({"subscription":push_subscription()}),
        Method::ReportPushPresence => {
            json!({"focus":{"focus":"background"},"activity":"unchanged"})
        }
        Method::ReadInboxThrough => json!({"session":id,"through":1}),
        Method::GetInboxAttention => json!({"sessions":[id]}),
        Method::ClaimNotification => {
            json!({"source":{"target":"session","key":{"session":id,"seq":1},"cursor":1}})
        }
        Method::ClearTerminalAttention => json!({"terminal":id,"revision":0}),
        Method::ReportTerminalActivity => json!({"terminal":id,"revision":0,"signal":"working"}),
        Method::GetInboxEntry => json!({"key":{"session":id,"seq":1}}),
        Method::MarkInbox => json!({"key":{"session":id,"seq":1},"read":"read"}),
        Method::ListUsageReports => json!({"scope":{"kind":"machine"},"refresh":"cached"}),
        Method::SetUsageSourceLookup => {
            json!({"source":"copilot","policy":"on","disclosure_version":1})
        }
        Method::InspectUsageReport => json!({"id":"sample:account","refresh":"cached"}),
        Method::GetUsageLimits => {
            json!({"scope":{"kind":"session","session":id},"refresh":"cached"})
        }
        Method::SetUsageLookup => json!({"policy":"off"}),
    };
    serde_json::from_value(json!({"method":method,"params":params}))
}

pub(crate) fn origin() -> crate::Origin {
    crate::Origin {
        node: crate::NodeId::random(),
        by: crate::OriginBy::Owner,
        scopes: Vec::new(),
    }
}

fn push_subscription() -> serde_json::Value {
    // Fictional material of the right shape: an uncompressed-point marker
    // and fixed lengths, base64url without padding. Nothing real is used.
    let key =
        "BAcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc";
    json!({"endpoint":"https://push.example/sample","p256dh":key,"auth":"CQkJCQkJCQkJCQkJCQkJCQ"})
}

fn pairing_link() -> crate::PairingLink {
    // Fictional material exists only in memory; no real link is read or logged.
    crate::PairingLink::encode(&crate::PairingOffer {
        v: crate::OfferVersion,
        node: crate::NodeId::random(),
        key: crate::NodePublicKey::from_bytes(Default::default()),
        relays: Vec::new(),
        direct: Vec::new(),
        invite: crate::InvitationSecret::from_bytes(Default::default()),
        expires: chrono::Utc::now(),
    })
    .unwrap()
}
