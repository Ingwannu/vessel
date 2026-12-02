//! Apply the current sound choice when a notice actually leaves the app.
//! A queued claim only records which channels it was eligible for earlier.

use vessel_app_view::{notices::NoticeKind, prefs::Alerts};

#[cfg_attr(test, derive(Default))]
pub(super) struct Audio {
    #[cfg(not(test))]
    sink: fn(NoticeKind),
    #[cfg(test)]
    sink: Vec<NoticeKind>,
}

#[cfg(not(test))]
impl Default for Audio {
    fn default() -> Self {
        Self {
            sink: vessel_app_link::sound::play,
        }
    }
}

impl Audio {
    pub(super) fn dispatch(&mut self, alerts: Alerts, kinds: impl Iterator<Item = NoticeKind>) {
        if !alerts.sound() {
            return;
        }
        let Some(kind) = kinds.min_by_key(|kind| match kind {
            NoticeKind::NeedsYou => 0,
            NoticeKind::Finished => 1,
        }) else {
            return;
        };
        #[cfg(not(test))]
        (self.sink)(kind);
        #[cfg(test)]
        self.sink.push(kind);
    }

    #[cfg(test)]
    pub(super) fn played(&self) -> &[NoticeKind] {
        &self.sink
    }
}
