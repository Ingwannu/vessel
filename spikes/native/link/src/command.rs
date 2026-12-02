//! What a screen asks of the link ([`Command`]), moved unchanged out of the crate root.
//!
//! [Decision Log]
//! - Purpose: every package registers its commands and events here, so the
//!   crate root stays under the 500-line budget and leaves the size list.
//! - Constraint: the type, its variants and their documentation are exactly
//!   what they were in `lib.rs`; the crate root re-exports it, so every
//!   caller keeps `vessel_app_link::Command`.
//! - Alternatives: raise the root's recorded size for each package (the
//!   list only shrinks), or each package extracting its own piece.
//! - Choice: one shared move before the packages start.
//! - Cost: one more file; no API, behaviour or dependency change.

use super::{
    Act, Offer, Prefs, agents, attachments, devices, machines, node_settings, search, workspace,
};
use vessel_proto::Delivery;
use vessel_proto::{
    AgentCommand, HarnessRef, OptionChoice, PermissionId, PermissionOptionId, SessionId,
};

/// What a screen asks of the link.
#[derive(Debug)]
pub enum Command {
    /// Usage reads and explicit account-limit actions.
    Usage(crate::usage::Ask),
    /// One schedule list or explicit mutation.
    Schedules(vessel_app_view::schedules::page::Request),
    /// One request from the current schedule editor.
    ScheduleForm(vessel_app_view::schedules::editor::io::Request),
    /// Passive read/follow bound to an authenticated deep-link destination.
    SessionAccess(crate::sessions::Access),
    /// Resolve a session for a deep link or Copy link without starting it.
    Sessions(crate::sessions::Ask),
    /// A correlated lifecycle mutation through existing session RPCs.
    SessionLifecycle(vessel_app_view::sessions::PendingLifecycle),
    /// Correlated creation distinguishes registration from first-message delivery.
    Create(super::creation::Ask),
    /// Scoped own-history discovery and import.
    History(crate::history::Ask),
    /// Host-local workspace catalog operation; identity survives alias changes.
    Labels(super::labels::Request),
    /// Change the name of the selected registry workspace.
    WorkspaceTitle(workspace::title::Request),
    /// A request for one machine’s Agents settings.
    Agents {
        /// Validated book key.
        machine: agents::MachineKey,
        /// Correlation ticket.
        request: vessel_proto::RequestId,
        /// The operation.
        ask: agents::Ask,
    },

    /// Read or edit the saved machine book.
    Machines(machines::Ask),
    /// Original-context readonly root, summary or diff acquisition.
    CodeSource(workspace::code_source::Request),
    /// Read the book again and connect to every node in it.
    Reload,
    /// Reconcile a known closed admission on the same actor as Fleet snapshots.
    /// An obsolete tag cannot retire a replacement, and carries no `NodeId` map.
    RetireConnection(vessel_app_view::connection::ConnectionTag),
    /// Ask about a machine's paired devices.
    Devices {
        /// The authenticated admission that supplied the page’s facts.
        context: vessel_app_view::devices::ConnectionContext,
        /// The page request identity.
        ticket: vessel_app_view::devices::Ticket,
        /// The device operation.
        ask: devices::Ask,
    },
    /// Read or change a machine's own settings.
    NodeSettings(node_settings::Ask),
    /// Read or keep a machine's terminal profiles (ADR 0117).
    TerminalProfiles(crate::terminal_profiles::Ask),
    /// A diagnostics call to one machine (ADR 0111).
    Diagnostics(crate::diagnostics::Ask),
    /// A plugin call to one machine (ADR 0115).
    Plugins(crate::plugins::Ask),
    /// The app's plugin catalog watcher or a plugin method call (ADR 0115,
    /// catalog and invoke), answered as `Event::PluginCatalog`.
    PluginCatalog(crate::plugins::Ask),
    /// Read-only sharing status for one selected machine.
    Sync {
        /// Its parsed node-book identity.
        machine: vessel_app_view::devices::MachineKey,
        /// Correlation identity reserved by the page.
        ticket: vessel_app_view::devices::Ticket,
    },
    /// Show a session's conversation: its records from the start, then as
    /// they arrive. Replaces the session followed before.
    Open {
        /// The machine.
        machine: String,
        /// The session.
        session: SessionId,
    },
    /// Send a prompt to a session (queued when a turn runs).
    Prompt {
        /// The machine.
        machine: String,
        /// The session.
        session: SessionId,
        /// What was typed.
        text: String,
        /// What it does while a turn runs (Settings' default send).
        delivery: Delivery,
    },
    /// Start a conversation: create the session, send its first prompt,
    /// and report it [`Event::Started`].
    Start {
        /// The machine.
        machine: String,
        /// The agent.
        harness: HarnessRef,
        /// The folder on the machine; `None` for its home.
        folder: Option<String>,
        /// The first prompt.
        prompt: String,
        /// The agent's options to start with (only those that change
        /// something, in the agent's order).
        options: Vec<OptionChoice>,
    },
    /// Ask what `harness` offers on `machine` before any session of it
    /// (`harness.options`); answered [`Event::Options`]. Takes seconds the
    /// first time (the node starts the agent to ask it), so it runs beside
    /// the other commands.
    Options {
        /// The machine.
        machine: String,
        /// The agent.
        harness: HarnessRef,
    },
    /// Keep the composers' drafts on this device (written on the blocking
    /// pool; nothing is answered). A browser keeps none.
    SaveDrafts(vessel_app_view::composer::drafts::Drafts),
    /// What a composer's files ask (track P's row c): a file sent, a
    /// conversation started for them, the prompt that names them.
    Files(attachments::Files),
    /// Keep `harness`'s `/` commands, as a session of it on `machine`
    /// reported them, on this device for the next run (its options' file;
    /// nothing is answered). A browser keeps none.
    KeepCommands {
        /// The machine.
        machine: String,
        /// The agent.
        harness: HarnessRef,
        /// Its commands, in its order.
        commands: Vec<AgentCommand>,
    },
    /// Start an ended or interrupted session again with its conversation
    /// (`session.resume`, protocol 10), then send it `text`; answered
    /// [`Event::Resumed`] or [`Event::ResumeFailed`].
    Resume {
        /// The machine.
        machine: String,
        /// The session.
        session: SessionId,
        /// What was typed.
        text: String,
    },
    /// Stop the running turn.
    Stop {
        /// The machine.
        machine: String,
        /// The session.
        session: SessionId,
    },
    /// Answer a permission the agent asked for.
    Answer {
        /// The machine.
        machine: String,
        /// The session.
        session: SessionId,
        /// The request.
        id: PermissionId,
        /// The answer chosen.
        option: PermissionOptionId,
    },
    /// Remember the person's choices (machine, agent, folders).
    // Prefs grew past large_enum_variant; a save is infrequent.
    SavePrefs(Box<Prefs>),
    /// Save remembered metadata while a whole settings update is settling.
    SaveRememberedPrefs(Box<Prefs>),
    /// Import or restore the app-local settings.
    PreferenceStore(crate::preference_store::Ask),
    /// Act on a session: rename, mark, start again, delete, kill, move,
    /// terminal input (answered by `Event::Acted`).
    Act {
        /// The machine.
        machine: String,
        /// The session.
        session: SessionId,
        /// What to do.
        act: Act,
    },
    /// Pair with a node from a pairing link, as `name` in the book.
    Pair {
        /// The decoded link.
        offer: Offer,
        /// The machine's name in the book.
        name: String,
        /// The person left the name empty (`name` is then a free name the
        /// app chose): use the node's own name instead when it makes a free
        /// book name.
        prefer_node_name: bool,
    },
    /// Ask a machine about its projects, worktrees, git or files; answered
    /// by [`Event::Workspace`] (`workspace`'s module says how).
    Workspace {
        /// The machine.
        machine: String,
        /// What is asked.
        ask: workspace::Ask,
    },
    /// Keep a file from the selected workspace, with its own progress stream.
    Download(workspace::Download),
    /// Search one machine's messages (`session.search`); answered by
    /// [`Event::Searched`].
    Search(search::Ask),
    /// Ask a machine before its notices are shown (ADR 0089
    /// `notification.claim`): answered as [`crate::Event::Claims`].
    Claims(crate::claims::Ask),
    /// Ask a machine before its terminals' notices are shown (ADR 0089
    /// `notification.claim`, a terminal's exact attention): answered as
    /// [`crate::Event::TerminalClaims`].
    TerminalClaims(crate::claims::TerminalAsk),
    /// The session shown was read through a record, on a machine that
    /// admits ADR 0089's protocol: `inbox.read` in place of a read mark
    /// (claims row 4). Nothing comes back; the session's list shows it.
    ReadInbox(crate::claims::ReadInbox),
    /// The person viewed a terminal: clear its attention at the exact
    /// revision shown (ADR 0089 `terminal.attention_clear`). Nothing comes
    /// back: the followed list shows the result.
    ClearTerminalAttention {
        /// The machine, by its book name.
        machine: String,
        /// Which terminal, at which revision.
        clear: vessel_proto::notifications::ClearTerminalAttention,
    },
    /// A workspace's shell terminals (ADR 0031); answered by
    /// `Event::Terminals`.
    Terminals(crate::terminals::Ask),
    /// Find the folder session that holds a notice's terminal; a find is
    /// answered by [`crate::Event::TerminalLocated`], none by nothing.
    LocateTerminal(crate::terminal_holder::Locate),
}
