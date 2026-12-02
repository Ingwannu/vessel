//! The session record combines compatibility rules in order so stripping a
//! newer field cannot bypass older archive, title, or attention projections.

use crate::board::{KanbanColumn, SessionBoard};
use crate::node::ProtocolVersion;
use crate::session::SessionInfo;
use crate::title::SessionTitle;

/// The first version whose ended sessions may sit outside the archive.
const ENDED_OUTSIDE_THE_ARCHIVE: ProtocolVersion = ProtocolVersion::new(10);

impl SessionInfo {
    /// This session as a peer speaking `protocol` reads it, or `None` when
    /// it needs no change. Unassigned or older peers receive neither label map; version
    /// 8-9 peers also keep an ended session in their archive placement.
    #[must_use]
    pub fn for_protocol(&self, protocol: ProtocolVersion) -> Option<Self> {
        let projected = self.for_protocol_with_mutation_time(protocol, crate::SESSION_MUTATIONS);
        let projected = self.inbox_bucket_for_protocol(projected, protocol);
        self.titles_for_protocol(projected, protocol)
    }

    /// After every other rule: a title, current or asked, longer than an
    /// older peer decodes is cut to what it decodes (TRACKER 801).
    fn titles_for_protocol(
        &self,
        projected: Option<Self>,
        protocol: ProtocolVersion,
    ) -> Option<Self> {
        let source = projected.as_ref().unwrap_or(self);
        let title = SessionTitle::optional_for_protocol(source.title.as_ref(), protocol);
        let asked = SessionTitle::optional_for_protocol(source.spec.title.as_ref(), protocol);
        if title.is_none() && asked.is_none() {
            return projected;
        }
        let mut info = projected.unwrap_or_else(|| self.clone());
        if let Some(title) = title {
            info.title = title;
        }
        if let Some(asked) = asked {
            info.spec.title = asked;
        }
        Some(info)
    }

    /// One projection rule also exercised with a synthetic assigned threshold.
    pub(crate) fn for_protocol_with_metadata(
        &self,
        protocol: ProtocolVersion,
        assigned: Option<ProtocolVersion>,
    ) -> Option<Self> {
        let strip = !crate::lifecycle_version::visible(assigned, protocol)
            && (!self.labels.is_empty()
                || !self.spec.labels.is_empty()
                || !self.listing.is_shown()
                || self.spec.listing.is_some());
        let archive = protocol < ENDED_OUTSIDE_THE_ARCHIVE && !self.status.is_live();
        if !strip && !archive {
            return None;
        }
        let mut info = self.clone();
        if strip {
            info.labels.clear();
            info.spec.labels.clear();
            info.listing = crate::SessionListing::Shown;
            info.spec.listing = None;
        }
        if !archive {
            return Some(info);
        }
        let Some(board) = self.board.as_ref() else {
            return strip.then_some(info);
        };
        if board.column == KanbanColumn::Archive {
            return strip.then_some(info);
        }
        info.board = Some(SessionBoard::archived(
            self.ended_at.unwrap_or(board.last_activity_at),
        ));
        Some(info)
    }

    /// Apply provenance after the head's label and archive projection, so
    /// hiding one feature never bypasses another field's compatibility.
    pub(crate) fn for_protocol_with_names(
        &self,
        protocol: ProtocolVersion,
        assigned: Option<ProtocolVersion>,
    ) -> Option<Self> {
        let projected = self.for_protocol_with_metadata(protocol, crate::lifecycle_version::SINCE);
        let source = projected.as_ref().unwrap_or(self);
        let origin = source.title_origin.for_protocol(protocol, assigned);
        if origin == source.title_origin {
            return projected;
        }
        let mut info = projected.unwrap_or_else(|| self.clone());
        info.title_origin = origin;
        Some(info)
    }
}
