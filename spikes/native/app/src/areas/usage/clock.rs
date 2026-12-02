//! Usage timers reread cached facts. Explicit actions own external lookup.
use crate::shell::Shell;
use std::time::Duration;
use vessel_app_kit::ui::{Context, Window};
use vessel_app_link::{Command, usage::Ask};
use vessel_app_view::{devices::Target, usage::Phase};
use vessel_proto::limits::LimitRefresh;
const CACHE_READ_EVERY: Duration = Duration::from_secs(60);
pub(super) const SUMMARY_READ_EVERY: Duration = Duration::from_secs(300);

pub(super) fn start(window: &Window, cx: &mut Context<'_, Shell>) {
    start_summary(window, cx);
    cx.spawn(async move |this, cx| {
        loop {
            cx.background_executor().timer(CACHE_READ_EVERY).await;
            if this
                .update(cx, |shell, cx| {
                    let visible = matches!(shell.areas.usage.target, Target::Online(_))
                        || shell.areas.usage.session.selection().is_some();
                    if visible {
                        shell.usage_cached_tick();
                        cx.notify();
                    }
                })
                .is_err()
            {
                break;
            }
        }
    })
    .detach();
}
// Keep the sidebar's five-minute cadence independent from an open Usage
// surface. The timer checks the actual window and display before asking.
fn start_summary(window: &Window, cx: &mut Context<'_, Shell>) {
    cx.spawn_in(window, async move |this, cx| {
        loop {
            cx.background_executor().timer(SUMMARY_READ_EVERY).await;
            if this
                .update_in(cx, |shell, window, _| shell.poll_usage_summary(window))
                .is_err()
            {
                break;
            }
        }
    })
    .detach();
}

impl Shell {
    fn usage_cached_tick(&mut self) {
        let state = &self.areas.usage;
        if state.policy_pending.is_some() || state.source_pending.is_some() {
            return;
        }
        if matches!(state.target, Target::Online(_))
            && !matches!(state.inventory.phase(), Phase::Loading { .. })
        {
            self.usage_accounts(vessel_app_view::usage::InventoryRefresh::Cached);
        }
        let reader = &mut self.areas.usage.session;
        if !matches!(reader.phase(), Phase::Loading { .. })
            && let Some(selection) = reader.selection().cloned()
            && let Some(request) = reader.request(selection)
        {
            self.command(Command::Usage(Ask::Session {
                request,
                refresh: LimitRefresh::Cached,
            }));
        }
    }
}
