//! One function per command. Each connects, does its calls, and prints;
//! formatting lives in `render` and `view`.

use std::net::SocketAddr;
use std::path::PathBuf;

use vessel_harness::HarnessEnv;
use vessel_node::{Config, Node, VesselMcp};
use vessel_proto::{
    EventSeq, HarnessRef, HarnessSessionId, ModelId, ProfileName, SessionMode, SessionSpec,
    SessionTitle,
};

use vessel_client::book::Resolved;

use crate::agents;
use crate::args::{AgentsCommand, Cli, Command, NodeCommand, Run, SessionCommand, Target};
use crate::attach::{self, terminal};
use crate::connect::{connect, connect_to, data_dir, is_here};
use crate::error::CliError;
use crate::selector::SessionSelector;
use crate::{
    automation, conversation, devices, fleet, init, io, nodes, remote, render, terminals, transfer,
    ui, workspace,
};

pub(crate) async fn run(cli: Cli) -> Result<(), CliError> {
    crate::presentation::check(&cli)?;
    let target = &cli.target;
    match cli.command {
        Command::Inbox { command } => crate::inbox::command(target, command).await,
        Command::Node { command } => node(target, command).await,
        Command::Nodes { command } => nodes::command(target, command).await,
        Command::Fleet { command } => Box::pin(fleet::command(target, command)).await,
        Command::Status => {
            let client = connect(target).await?.client;
            let node = client.node_info().await?;
            let harnesses = client.harnesses().await?;
            let text = format!("{}\n{}", render::node(&node), render::harnesses(&harnesses));
            Ok(io::out(text.as_bytes()).await?)
        }
        Command::Harnesses => {
            let client = connect(target).await?.client;
            let text = render::harnesses(&client.harnesses().await?);
            Ok(io::out(text.as_bytes()).await?)
        }
        Command::Profiles { harness, reload } => Box::pin(profiles(target, harness, reload)).await,
        Command::Agents { command } => {
            Box::pin(agents::agents(
                target,
                command.unwrap_or(AgentsCommand::List),
            ))
            .await
        }
        Command::Models => crate::formatted_models::run(target, cli.output.presentation()).await,
        Command::Sessions { status_priority } => list_sessions(target, status_priority).await,
        Command::Run(run) => run_session(target, run).await,
        Command::Project { command } => workspace::project(target, command).await,
        Command::Workspace { command } => {
            Box::pin(workspace::registry_command(target, command)).await
        }
        Command::Worktree { command } => workspace::worktree(target, command).await,
        Command::Pr { command } => crate::forge::pr(target, command).await,
        Command::Shell(shell) => terminals::shell(target, shell).await,
        Command::Script { command } => terminals::script(target, command).await,
        Command::Ports(ports) => terminals::ports(target, &ports).await,
        Command::Usage { command } => {
            crate::usage::run(target, command, cli.output.presentation()).await
        }
        Command::Schedule { command } => {
            automation::schedule(target, command, cli.output.presentation()).await
        }
        Command::Prompt { command } => automation::prompt(target, command).await,
        Command::Plugin { command } => {
            Box::pin(crate::plugins::command(
                target,
                command,
                cli.output.presentation(),
            ))
            .await
        }
        Command::Attach { session, from } => {
            let connected = connect(target).await?;
            let info = session.resolve(&connected.client).await?;
            attach::attach(&connected, &info, from).await
        }
        Command::Send(send) => conversation::send(target, send).await,
        Command::Log(log) => log_command(target, &log).await,
        Command::Search(search) => crate::search::search(target, search).await,
        Command::History(history) => crate::history::history(target, history).await,
        Command::Kill { session } => {
            let client = connect(target).await?.client;
            let info = session.resolve(&client).await?;
            Ok(client.kill(info.id).await?)
        }
        Command::Mcp => Ok(Box::pin(vessel_mcp::run_stdio()).await?),
        Command::Hooks { agent, event } => {
            crate::hooks::run(&agent, &event).await;
            Ok(())
        }
        Command::Init(args) => {
            let options = init::Options {
                service: args.service,
                join: args.join,
                consent: init::Consent::new(args.yes, args.install),
                home: args.home.or_else(dirs::home_dir).ok_or(CliError::NoHome)?,
            };
            Box::pin(init::run(data_dir(target)?, options)).await
        }
        Command::Session { command } => Box::pin(session(target, command)).await,
        Command::Ui(args) => Box::pin(ui::ui(target, args)).await,
    }
}

/// `vessel node ...`.
async fn list_sessions(target: &Target, status_priority: bool) -> Result<(), CliError> {
    let client = connect(target).await?.client;
    let mut sessions = client.sessions().await?;
    if status_priority {
        if sessions
            .iter()
            .any(|session| session.state_bucket.is_none())
        {
            return Err(CliError::SessionPriorityUnavailable);
        }
        sessions.sort_by_key(|session| {
            session
                .state_bucket
                .map(|bucket| bucket.list_priority(&session.status))
        });
    }
    let text = render::sessions(&sessions);
    Ok(io::out(text.as_bytes()).await?)
}

async fn node(target: &Target, command: NodeCommand) -> Result<(), CliError> {
    match command {
        NodeCommand::Start {
            bind,
            name,
            lsp_config,
            lsp_roots,
            lsp_full_roots,
        } => node_start(target, bind, name, lsp_config, lsp_roots, lsp_full_roots).await,
        NodeCommand::Install(install) => remote::install(target, install).await,
        NodeCommand::Update(update) => remote::update(target, update).await,
        NodeCommand::Stop(args) => crate::node_ctl::stop(target, args).await,
        NodeCommand::Diagnostics { json } => {
            let output = if json {
                crate::diagnostics::Output::Json
            } else {
                crate::diagnostics::Output::Text
            };
            Ok(crate::diagnostics::command(target, output).await?)
        }
        NodeCommand::Status => {
            let client = connect(target).await?.client;
            let node = client.node_info().await?;
            let sessions = client.sessions().await?;
            let text = render::node_status(&node, &sessions, env!("CARGO_PKG_VERSION"));
            Ok(io::out(text.as_bytes()).await?)
        }
        NodeCommand::Pair {
            label,
            ttl,
            read_only,
        } => devices::pair(target, label, ttl, read_only).await,
        NodeCommand::Devices { command } => devices::devices(target, command).await,
        NodeCommand::Settings {
            park_after,
            driver,
            plugins,
            resume_on_startup,
            resume_prompt,
        } => {
            crate::node_settings::run(
                target,
                park_after,
                &driver,
                plugins,
                resume_on_startup,
                resume_prompt,
            )
            .await
        }
    }
}

/// `vessel session ...`.
async fn session(target: &Target, command: SessionCommand) -> Result<(), CliError> {
    match command {
        SessionCommand::Modes { session } => {
            Box::pin(crate::session_modes::list(target, &session)).await
        }
        SessionCommand::Mode {
            session,
            mode,
            option,
        } => Box::pin(crate::session_modes::set(target, &session, mode, option)).await,
        SessionCommand::Rename { session, title } => {
            Box::pin(rename_session(target, &session, title)).await
        }
        SessionCommand::MoveProfile {
            session,
            profile,
            force,
        } => Box::pin(move_profile(target, &session, profile, force)).await,
        SessionCommand::Copy { to, start } => {
            Box::pin(transfer::copy_session(target, to, start, false)).await
        }
        SessionCommand::Move { to } => {
            Box::pin(transfer::copy_session(target, to, true, true)).await
        }
        SessionCommand::Inspect { session } => Box::pin(inspect_session(target, &session)).await,
        SessionCommand::Conversation(command) => {
            Box::pin(conversation::command(target, command)).await
        }
    }
}

/// Read the canonical snapshot from one authenticated node before printing it.
async fn inspect_session(target: &Target, session: &SessionSelector) -> Result<(), CliError> {
    let client = connect(target).await?.client;
    let id = session.resolve_id(&client).await?;
    let info = client.session(id).await?;
    if info.id != id {
        return Err(CliError::InspectSessionReceipt(id));
    }
    Ok(io::out(render::session_inspection(client.node().id, &info).as_bytes()).await?)
}

/// Print the title acknowledged by the selected node.
async fn rename_session(
    target: &Target,
    session: &SessionSelector,
    title: SessionTitle,
) -> Result<(), CliError> {
    let client = connect(target).await?.client;
    let id = session.resolve_id(&client).await?;
    let info = client.rename(id, title).await?;
    let Some(title) = info.title.filter(|_| info.id == id) else {
        return Err(CliError::RenameSessionReceipt(id));
    };
    Ok(io::out(format!("{id}: {title}\n").as_bytes()).await?)
}

/// `vessel session move-profile`: the node moves the session; print where
/// it runs now.
async fn move_profile(
    target: &Target,
    session: &SessionSelector,
    profile: ProfileName,
    force: bool,
) -> Result<(), CliError> {
    let client = connect(target).await?.client;
    let info = session.resolve(&client).await?;
    let moved = client.move_profile(info.id, Some(profile), force).await?;
    let line = format!(
        "{} now runs under {}\n",
        moved.id,
        render::profile(moved.profile.as_ref())
    );
    Ok(io::out(line.as_bytes()).await?)
}

/// `vessel profiles`: list them, after a reload if asked.
async fn profiles(
    target: &Target,
    harness: Option<HarnessRef>,
    reload: bool,
) -> Result<(), CliError> {
    let client = connect(target).await?.client;
    let profiles = if reload {
        let reloaded = client.reload_profiles().await?;
        match harness {
            Some(harness) => reloaded
                .into_iter()
                .filter(|profile| profile.harness == harness)
                .collect(),
            None => reloaded,
        }
    } else {
        client.profiles(harness).await?
    };
    Ok(io::out(render::profiles(&profiles).as_bytes()).await?)
}

async fn node_start(
    target: &Target,
    bind: SocketAddr,
    name: Option<String>,
    lsp_config: Option<PathBuf>,
    lsp_roots: Vec<PathBuf>,
    lsp_full_roots: Vec<PathBuf>,
) -> Result<(), CliError> {
    // The binary, so the account it runs as comes from its own environment
    // (`HarnessEnv`; the library never reads it).
    let env = HarnessEnv::from_vars(dirs::home_dir().ok_or(CliError::NoHome)?, |name| {
        std::env::var_os(name)
    });
    let mut config = Config::new(data_dir(target)?, env);
    config.limits = vessel_harness::LimitProbe::Local;
    config.limit_environment =
        vessel_harness::LimitEnvironment::from_vars(|name| std::env::var_os(name));
    // Terminals (protocol 11): the shell and the credentials, from this
    // binary's own environment.
    config.terminals = vessel_node::TerminalsConfig::detect(
        |name| std::env::var_os(name),
        std::env::vars_os().map(|(name, _)| name),
        |name| config.harness_lookup.find(name),
    );
    config.bind = Some(bind);
    config.name = name;
    config.lsp.registry.search_path = std::env::var_os("PATH").unwrap_or_default();
    config.lsp.registry.system_root = std::env::var_os("SystemRoot");
    if let Some(path) = lsp_config {
        vessel_node::load_lsp_config(&mut config, &path).await?;
    }
    config.lsp_roots.extend(
        lsp_roots
            .into_iter()
            .map(|path| vessel_node::LspRoot {
                path,
                full_analysis: false,
            })
            .chain(lsp_full_roots.into_iter().map(|path| vessel_node::LspRoot {
                path,
                full_analysis: true,
            })),
    );
    // Sessions' agents reach this node through this executable's `mcp`
    // command (ADR 0013).
    config.vessel_mcp = std::env::current_exe().ok().map(VesselMcp::vessel);
    // Pull requests (ADR 0029): this environment's tokens and the
    // machine's `gh`, found here (the library reads no environment).
    config.forge = vessel_node::ForgeSetup::found(
        |name| std::env::var_os(name),
        &config.harness_lookup,
        &config.data_dir,
    );
    // Before the node says it listens, so a stop sent then stops it
    // cleanly (`vessel_node::StopSignals`).
    let stop = vessel_node::StopSignals::listen();
    let node = Node::start(config).await?;
    let address = node.address().unwrap_or(bind);
    let started = format!(
        "[vessel] node {} listening on {address}; Ctrl-C stops it\n",
        node.info().name,
    );
    io::note(&started).await?;
    // A client's `node.stop` (protocol 3) stops it too.
    tokio::select! {
        () = stop.stopped() => {}
        () = node.stop_requested() => {}
    }
    io::note("[vessel] stopping\n").await?;
    Ok(node.stop().await?)
}

async fn run_session(target: &Target, run: Run) -> Result<(), CliError> {
    // The spec is checked before connecting, so a bad `--cwd` fails without
    // touching the network. An added agent has no terminal (ADR 0032): it
    // runs as a conversation without `--structured`, and its arguments are
    // its definition's.
    let added = run.harness.added().is_some();
    if run.prompt.is_some() && !run.structured && !added {
        return Err(CliError::Usage("--prompt requires a structured session"));
    }
    if added && !run.args.is_empty() {
        return Err(CliError::Usage(
            "an added agent runs only as a conversation; its arguments are in its definition \
             (`vessel agents add --replace`)",
        ));
    }
    let mode = if run.structured || added {
        SessionMode::Structured {
            model: run.model.map(ModelId::new),
            resume: run.resume.map(HarnessSessionId::new),
            options: Vec::new(),
        }
    } else {
        SessionMode::Terminal {
            args: run.args,
            size: terminal::window_size().unwrap_or_default(),
        }
    };
    let (resolved, book) = nodes::resolve(target)?;
    let mut spec = SessionSpec::new(run.harness, mode);
    spec.cwd = run.cwd.map(|cwd| node_cwd(&resolved, cwd)).transpose()?;
    spec.profile = run.profile;
    spec.title = run.title;
    let connected = connect_to(target, &resolved, &book).await?;
    // Pending metadata must refuse before placement can create a worktree.
    connected
        .client
        .check_call(&vessel_proto::Call::CreateSession(
            vessel_proto::CreateSession { spec: spec.clone() },
        ))?;
    // A place (protocol 10): the node fills `cwd` with its folder.
    spec.place = workspace::place(
        &connected.client,
        run.project.as_deref(),
        run.dir.as_deref(),
        run.new_worktree,
        run.worktree.as_deref(),
    )
    .await?
    .map(Box::new);
    let info = connected.client.create_session(spec).await?;
    if let Some(prompt) = run.prompt {
        conversation::initial_prompt(&connected.client, info.id, prompt).await?;
    }
    if run.detach {
        return Ok(io::out(format!("{}\n", info.id).as_bytes()).await?);
    }
    io::note(&format!("[vessel] session {}\n", info.id)).await?;
    attach::attach(&connected, &info, EventSeq::ZERO).await
}

/// `--cwd` as the node needs it: an absolute path on the node's machine.
///
/// The node refuses relative directories (they would be resolved against
/// wherever `vesseld` happens to run). A relative `--cwd` means "relative
/// to where I am", which only has a meaning when the node runs on this
/// machine: then it is resolved against this process's current directory.
/// For a node on another machine there is no such place, so it is refused
/// here with an error saying so, instead of being sent and failing there
/// with a less helpful one. "This machine" is a loopback websocket node, as
/// for the token file (`connect`); an SSH node is another machine.
pub(crate) fn node_cwd(resolved: &Resolved, cwd: PathBuf) -> Result<PathBuf, CliError> {
    if cwd.is_absolute() {
        return Ok(cwd);
    }
    if !is_here(resolved) {
        return Err(CliError::RelativeCwd {
            cwd,
            node: nodes::label(resolved),
        });
    }
    Ok(std::path::absolute(&cwd)?)
}

/// Print a session's log (see `log` for the order of stdout and stderr).
async fn log_command(target: &Target, log: &crate::args::Log) -> Result<(), CliError> {
    let client = connect(target).await?.client;
    let info = log.session.resolve(&client).await?;
    crate::log::print(&client, &info, log).await
}

#[cfg(test)]
mod tests {
    use vessel_client::book::Origin;

    use super::*;

    fn resolved(node: &str) -> Resolved {
        Resolved {
            name: None,
            address: node.parse().unwrap(),
            token: None,
            credential: None,
            pinned: None,
            origin: Origin::Named,
        }
    }

    #[test]
    fn a_relative_cwd_is_resolved_here_only_for_a_node_on_this_machine() {
        let here = std::env::current_dir().unwrap();
        let local = node_cwd(&resolved("127.0.0.1:7077"), PathBuf::from("project")).unwrap();
        assert_eq!(local, here.join("project"));
        let absolute = here.join("elsewhere");
        assert_eq!(
            node_cwd(&resolved("gpu-box"), absolute.clone()).unwrap(),
            absolute
        );
        for remote in ["gpu-box", "me@127.0.0.1", "ssh://localhost"] {
            assert!(
                matches!(
                    node_cwd(&resolved(remote), PathBuf::from("project")),
                    Err(CliError::RelativeCwd { .. })
                ),
                "{remote}"
            );
        }
    }
}
