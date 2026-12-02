//! Account selection follows an opaque report ID through streamed reads.
//! A failed stream has no authority to remove accounts from the last list.

use vessel_app_link::paseo::notices::{ReportId, ReportRead, UsageReport};

#[derive(Default)]
pub(super) struct Inventory {
    kept: Vec<UsageReport>,
    pending: Vec<UsageReport>,
    picked: Option<ReportId>,
}

impl Inventory {
    pub(super) fn clear(&mut self) {
        self.kept.clear();
        self.pending.clear();
        // A same-host reconnect revalidates the selection against fresh data.
    }

    pub(super) fn discard_pending(&mut self) {
        self.pending.clear();
    }

    pub(super) fn update(&mut self, report: UsageReport) {
        upsert(&mut self.pending, report);
    }

    pub(super) fn select(&mut self, id: &ReportId) {
        if self.rows().any(|report| &report.id == id) {
            self.picked = Some(id.clone());
        }
    }

    pub(super) fn rows(&self) -> impl Iterator<Item = &UsageReport> {
        self.kept
            .iter()
            .map(|report| self.pending_report(&report.id).unwrap_or(report))
            .chain(
                self.pending
                    .iter()
                    .filter(|report| !self.kept.iter().any(|kept| kept.id == report.id)),
            )
    }

    pub(super) fn selected(&self) -> Option<&UsageReport> {
        self.picked
            .as_ref()
            .and_then(|id| self.rows().find(|report| &report.id == id))
            .or_else(|| self.rows().next())
    }

    pub(super) fn finish(&mut self, read: &ReportRead) {
        let pending = std::mem::take(&mut self.pending);
        match read {
            ReportRead::Cached | ReportRead::RefreshAll => self.kept = pending,
            ReportRead::RefreshAccount(id) => {
                if let Some(report) = pending.into_iter().find(|report| &report.id == id) {
                    upsert(&mut self.kept, report);
                } else {
                    self.kept.retain(|report| &report.id != id);
                }
            }
        }
        self.picked = self.selected().map(|report| report.id.clone());
    }

    fn pending_report(&self, id: &ReportId) -> Option<&UsageReport> {
        self.pending.iter().find(|report| &report.id == id)
    }
}

fn upsert(reports: &mut Vec<UsageReport>, value: UsageReport) {
    if let Some(existing) = reports.iter_mut().find(|report| report.id == value.id) {
        *existing = value;
    } else {
        reports.push(value);
    }
}
