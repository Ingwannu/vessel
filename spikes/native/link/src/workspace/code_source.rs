//! Readonly code acquisitions retain their original context, ticket and guard.
//! This adds no root resolver, node method, source controller or authority.
use crate::DeliveryGuard;
use vessel_app_view::{
    connection::ConnectionContext,
    workspace::{file_scope::FileScope, file_ticket::FileTicket, problem::Problem},
};
use vessel_proto::{
    SessionId, SessionInfo,
    workspace::{
        BranchName, CommitPage, DiffSummary, DirListing, FileDiff, FileRead, GetChanges,
        GetFileDiff, GitStatus, ReadLog,
        panel_files::{ObserveFile, ObservedFile},
    },
};
#[cfg(not(target_arch = "wasm32"))]
mod run;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use run::Hub;

/// Existing readonly calls with their owner-allocated original correlation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// Resolve the explicitly selected session, never cwd or another alias.
    Root {
        /// Original admission.
        context: ConnectionContext,
        /// Original session.
        session: SessionId,
        /// Root acquisition identity.
        ticket: FileTicket,
    },
    /// Read the current branch of the checkout chosen in the sidebar.
    Branch {
        /// Original node and typed checkout.
        scope: FileScope,
        /// The sidebar's clipboard request identity.
        ticket: FileTicket,
    },
    /// Read the workspace header's Forge facts for an exact session checkout.
    HeaderStatus {
        /// The original admission and expected typed checkout.
        scope: FileScope,
        /// Recheck this session's root before reading Git status.
        session: SessionId,
        /// Discovery or explicit-open request identity.
        ticket: FileTicket,
    },
    /// Retry the Files root listing on the original admitted checkout.
    FolderRetry {
        /// Original root and connection admission.
        scope: FileScope,
        /// Exact acquisition of the workspace root.
        root_ticket: FileTicket,
        /// Identity of this retry.
        ticket: FileTicket,
    },
    /// List recent commits for the checkout that owns the Changes picker.
    History {
        /// Original root and connection admission.
        scope: FileScope,
        /// Exact root acquisition.
        root_ticket: FileTicket,
        /// Exact opening of the history picker.
        ticket: FileTicket,
        /// Existing typed history request.
        ask: ReadLog,
    },
    /// Read the comparison selected by this root acquisition.
    Summary {
        /// Original root facts.
        scope: FileScope,
        /// Root acquisition identity.
        root_ticket: FileTicket,
        /// Summary identity.
        ticket: FileTicket,
        /// Existing typed request.
        ask: GetChanges,
    },
    /// Read one page belonging to this exact summary acquisition.
    Diff {
        /// Original root facts.
        scope: FileScope,
        /// Root acquisition identity.
        root_ticket: FileTicket,
        /// Parent summary identity.
        summary: FileTicket,
        /// Page identity.
        ticket: FileTicket,
        /// Existing typed request.
        ask: GetFileDiff,
    },
    /// Observe a retained file through a specifically selected new admission.
    FileWatch(FileWatch),
}

/// One observation on a retained file, including the opening and request IDs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileWatch {
    /// The original physical root paired with the new authenticated admission.
    pub scope: FileScope,
    /// The retained session checked before the first observation of this epoch.
    pub verify_session: Option<SessionId>,
    /// Identity of the retained Files document.
    pub opening: FileTicket,
    /// Identity of this observation and optional read.
    pub ticket: FileTicket,
    /// Existing node observation, repeated with the last disk snapshot.
    pub ask: ObserveFile,
    /// Limit for reading a newly observed revision.
    pub page_limit: Option<u32>,
}

/// A snapshot and, when it differed from the anchor, a read on the same lease.
#[derive(Debug)]
pub struct FileObservation {
    /// The disk state used as the next observation anchor.
    pub observed: ObservedFile,
    /// The fresh page, obtained through the same selected connection.
    pub page: Option<Result<FileRead, Problem>>,
}
/// A typed body, never re-associated with a later selected connection.
#[derive(Debug)]
pub enum Body {
    /// Session metadata supplies the existing physical root projection.
    Root(Result<Box<SessionInfo>, Problem>),
    /// Current named branch, if HEAD is attached.
    Branch(Result<Option<BranchName>, Problem>),
    /// Guarded Git facts for the workspace header.
    HeaderStatus(Result<Box<GitStatus>, Problem>),
    /// The retried workspace root listing.
    FolderRetry(Result<DirListing, Problem>),
    /// The checkout's history page.
    History(Result<CommitPage, Problem>),
    /// The actual summary that will be drawn.
    Summary(Result<DiffSummary, Problem>),
    /// The actual next page that will be appended.
    Diff(Result<FileDiff, Problem>),
    /// Disk state for the guarded retained opening.
    FileWatch(Result<FileObservation, Problem>),
}
/// A result's weak guard is minted only from its actual selected connection.
#[derive(Debug)]
pub struct Answer {
    /// Exact originating request, including root and monotonic ticket.
    request: Request,
    /// None for local refusal; never yields admitted shown data.
    guard: Option<DeliveryGuard>,
    /// Existing typed readonly payload or redacted failure.
    body: Body,
}
impl Request {
    /// Original admission, not a lookup by node or current route.
    #[must_use]
    pub const fn context(&self) -> &ConnectionContext {
        match self {
            Self::Root { context, .. } => context,
            Self::FileWatch(watch) => watch.scope.connection(),
            Self::Branch { scope, .. }
            | Self::HeaderStatus { scope, .. }
            | Self::FolderRetry { scope, .. }
            | Self::History { scope, .. }
            | Self::Summary { scope, .. }
            | Self::Diff { scope, .. } => scope.connection(),
        }
    }
    /// Refusal preserves the exact request and cannot manufacture a guard.
    #[must_use]
    pub fn refused(self, problem: Problem) -> Answer {
        let body = match &self {
            Self::Root { .. } => Body::Root(Err(problem)),
            Self::Branch { .. } => Body::Branch(Err(problem)),
            Self::HeaderStatus { .. } => Body::HeaderStatus(Err(problem)),
            Self::FolderRetry { .. } => Body::FolderRetry(Err(problem)),
            Self::History { .. } => Body::History(Err(problem)),
            Self::Summary { .. } => Body::Summary(Err(problem)),
            Self::Diff { .. } => Body::Diff(Err(problem)),
            Self::FileWatch(_) => Body::FileWatch(Err(problem)),
        };
        Answer {
            request: self,
            guard: None,
            body,
        }
    }
}

impl Answer {
    /// Original request facts; callers cannot re-stamp the closed envelope.
    #[must_use]
    pub const fn request(&self) -> &Request {
        &self.request
    }
    /// Check the same actual lease immediately, without waiting for Fleet.
    #[must_use]
    pub fn is_current(&self) -> bool {
        self.guard
            .as_ref()
            .is_some_and(|guard| guard.validate(self.request.context()).is_ok())
    }
    /// Settle the original owner, then validate its exact facts before install.
    #[must_use]
    pub fn into_parts(self) -> (Request, Option<DeliveryGuard>, Body) {
        (self.request, self.guard, self.body)
    }
}
