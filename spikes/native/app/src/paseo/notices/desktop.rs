//! Native banners and their process-local, one-use activation records.
//! A platform callback carries an opaque tag. Routing goes through `desktop_entry`.

use std::collections::VecDeque;

use gpui::{App, Global, SharedString, SystemNotification, SystemNotificationResponse};
use vessel_app_link::paseo::notices::{
    Attention, AttentionKind, Delivery, NoticeAgent, Presence, Visibility,
};
use vessel_app_view::{
    notices::NoticeKind,
    prefs::{PaseoNoticeSetting, PaseoNotices},
};

use crate::paseo::{desktop_entry::NotificationSender, settings::local_preferences};

const MAX_BANNERS: usize = 80;

pub(super) struct Desktop {
    sender: NotificationSender,
    ready: bool,
    viewed_agent: Option<NoticeAgent>,
    entries: VecDeque<Banner>,
}

impl Global for Desktop {}

struct Banner {
    tag: SharedString,
    target: Option<Target>,
}

struct Target {
    host: String,
    agent: NoticeAgent,
}

/// Install the process's single response callback before any notification.
pub(in crate::paseo) fn install_desktop(cx: &mut App, sender: NotificationSender) {
    if cx.has_global::<Desktop>() {
        return;
    }
    let ready = platform_ready(cx);
    let identity = if cfg!(target_os = "windows") {
        "Vessel.Gpui"
    } else if cfg!(target_os = "macos") {
        "net.teamwicked.vessel.gpui"
    } else {
        "vessel-gpui"
    };
    cx.set_app_identity(identity, "Vessel GPUI");
    cx.set_global(Desktop {
        sender,
        ready,
        viewed_agent: None,
        entries: VecDeque::new(),
    });
    cx.on_system_notification_response(|response, cx| on_response(&response, cx));
}

/// Feed only an actually visible agent route into the daemon's focus policy.
pub(in crate::paseo) fn viewing_agent(cx: &mut App, agent: Option<&str>) {
    let agent = agent.and_then(|id| NoticeAgent::checked(id.to_owned()));
    if cx
        .try_global::<Desktop>()
        .is_some_and(|desktop| desktop.viewed_agent != agent)
    {
        cx.global_mut::<Desktop>().viewed_agent = agent;
    }
}

pub(super) fn focused(cx: &App) -> Option<&NoticeAgent> {
    cx.try_global::<Desktop>()
        .and_then(|desktop| desktop.viewed_agent.as_ref())
}

pub(super) fn ready(cx: &App) -> bool {
    cx.try_global::<Desktop>()
        .is_some_and(|desktop| desktop.ready)
}

pub(super) const fn sound_supported() -> bool {
    cfg!(any(target_os = "linux", target_os = "windows"))
}

fn platform_ready(cx: &App) -> bool {
    if cfg!(target_os = "linux") {
        std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_some()
            || std::env::var_os("XDG_RUNTIME_DIR")
                .is_some_and(|root| std::path::Path::new(&root).join("bus").exists())
    } else if cfg!(target_os = "macos") {
        cx.app_path()
            .is_ok_and(|path| path.extension().is_some_and(|ext| ext == "app"))
    } else {
        cfg!(target_os = "windows")
    }
}

pub(super) fn preferences(cx: &App) -> Option<&PaseoNotices> {
    local_preferences::preferences(cx).map(|prefs| &prefs.paseo_notices)
}

pub(super) fn deliver(
    cx: &mut App,
    host: &str,
    notice: &Attention,
    fallback_title: &str,
    window: &Presence,
) {
    let Some(prefs) = preferences(cx) else {
        return;
    };
    if !ready(cx) || notice.delivery != Delivery::Elected || !allowed(prefs, notice) {
        return;
    }
    // A route transition can precede its heartbeat. Check focus at display
    // time too, so a late frame cannot banner the conversation already shown.
    if window.visibility == Visibility::Active
        && notice
            .agent
            .as_ref()
            .is_some_and(|agent| Some(agent) == window.focused_agent.as_ref())
    {
        return;
    }
    let sound = prefs.enabled(&PaseoNoticeSetting::Sound);
    let target = notice.agent.clone().map(|agent| Target {
        host: host.to_owned(),
        agent,
    });
    let title = limited(fallback_title, 160);
    let preview = notice
        .body
        .as_deref()
        .map_or_else(String::new, |text| limited(text, 500));
    let body = if cfg!(target_os = "linux") {
        // The D-Bus notification body can interpret Pango markup. Preserve
        // plain text, including plugin strings containing bracketed URLs.
        preview
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    } else {
        preview
    };
    show(cx, title, body, target);
    if sound && sound_supported() {
        vessel_app_link::sound::play(match notice.kind {
            AttentionKind::AgentFinished | AttentionKind::TerminalFinished => NoticeKind::Finished,
            AttentionKind::AgentError
            | AttentionKind::AgentPermission
            | AttentionKind::TerminalInput
            | AttentionKind::Plugin => NoticeKind::NeedsYou,
        });
    }
}

fn allowed(prefs: &PaseoNotices, notice: &Attention) -> bool {
    if !prefs.enabled(&PaseoNoticeSetting::System) {
        return false;
    }
    let setting = match notice.kind {
        AttentionKind::AgentPermission => PaseoNoticeSetting::AgentPermission,
        AttentionKind::AgentError => PaseoNoticeSetting::AgentError,
        AttentionKind::AgentFinished => PaseoNoticeSetting::AgentFinished,
        AttentionKind::TerminalInput => PaseoNoticeSetting::TerminalInput,
        AttentionKind::TerminalFinished => PaseoNoticeSetting::TerminalFinished,
        AttentionKind::Plugin => {
            return prefs.enabled(&PaseoNoticeSetting::Plugins)
                && notice.plugin.as_ref().is_some_and(|plugin| {
                    prefs.enabled(&PaseoNoticeSetting::Plugin(plugin.clone()))
                });
        }
    };
    prefs.enabled(&setting)
}

pub(super) fn reconcile(cx: &mut App) {
    if !cx.has_global::<Desktop>()
        || preferences(cx).is_some_and(|prefs| prefs.enabled(&PaseoNoticeSetting::System))
    {
        return;
    }
    let entries = std::mem::take(&mut cx.global_mut::<Desktop>().entries);
    for entry in entries {
        cx.dismiss_system_notification(&entry.tag);
    }
}

pub(super) fn test(cx: &mut App, title: &str, body: &str) {
    if ready(cx) && preferences(cx).is_some_and(|prefs| prefs.enabled(&PaseoNoticeSetting::System))
    {
        show(cx, title.to_owned(), body.to_owned(), None);
    }
}

fn show(cx: &mut App, title: String, body: String, target: Option<Target>) {
    let tag = SharedString::from(format!("vessel-gpui-{}", vessel_proto::SessionId::random()));
    let desktop = cx.global_mut::<Desktop>();
    let expired = if desktop.entries.len() == MAX_BANNERS {
        desktop.entries.pop_front()
    } else {
        None
    };
    desktop.entries.push_back(Banner {
        tag: tag.clone(),
        target,
    });
    if let Some(expired) = expired {
        cx.dismiss_system_notification(&expired.tag);
    }
    cx.show_system_notification(SystemNotification {
        tag,
        title: title.into(),
        body: body.into(),
        actions: Vec::new(),
    });
}

fn on_response(response: &SystemNotificationResponse, cx: &mut App) {
    if response.action_id.is_some() {
        return;
    }
    let desktop = cx.global_mut::<Desktop>();
    let Some(index) = desktop
        .entries
        .iter()
        .position(|entry| entry.tag == response.tag)
    else {
        return;
    };
    let target = desktop.entries.remove(index).and_then(|entry| entry.target);
    let sender = desktop.sender.clone();
    cx.dismiss_system_notification(&response.tag);
    if preferences(cx).is_some_and(|prefs| prefs.enabled(&PaseoNoticeSetting::System))
        && let Some(target) = target
    {
        let _queued = sender.open_agent(&target.host, target.agent.as_str());
    }
}

fn limited(text: &str, max_chars: usize) -> String {
    text.trim()
        .chars()
        .filter(|ch| !ch.is_control())
        .take(max_chars)
        .collect()
}
