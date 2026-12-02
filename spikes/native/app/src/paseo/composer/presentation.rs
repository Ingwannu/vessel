//! Apply local key, language, and width choices without replacing the field
//! or touching the daemon-bound draft and pending-send state.

use gpui::{App, Window};
use vessel_app_kit::{
    breakpoint,
    field::{
        SendOn,
        composer_layout::{ComposerFont, ComposerLayout, ComposerViewport},
    },
};
use vessel_app_view::prefs::{ContentWidth, SendKey, send_key_label};

use crate::paseo::settings::local_preferences;

pub(super) struct Presentation {
    pub(super) compact: bool,
    pub(super) placeholder: String,
    pub(super) width: Option<u16>,
    send: SendKey,
}

pub(super) fn read(window: &Window, cx: &App) -> Presentation {
    let compact = breakpoint::phone(window);
    let prefs = local_preferences::preferences(cx);
    let send = prefs.map_or_else(SendKey::default, |prefs| prefs.composer.send);
    let width = prefs
        .map_or_else(ContentWidth::default, |prefs| {
            prefs.appearance.content_width
        })
        .points();
    let placeholder = local_preferences::words(cx).map_or_else(
        || "Message the agent…".to_owned(),
        |words| {
            let words = words.composer_shell();
            if compact {
                return words.chat_input().to_owned();
            }
            let key = send_key_label(send, local_preferences::primary_key());
            words
                .session_placeholder(&key)
                .unwrap_or_else(|_| words.chat_input().to_owned())
        },
    );
    Presentation {
        compact,
        placeholder,
        width,
        send,
    }
}

impl Presentation {
    pub(super) fn layout(&self, window: &Window) -> ComposerLayout {
        let viewport = if self.compact {
            ComposerViewport::Compact
        } else {
            ComposerViewport::Desktop(window.viewport_size().height)
        };
        let send = match self.send {
            SendKey::Enter => SendOn::Enter,
            SendKey::ModEnter => SendOn::ModEnter,
        };
        ComposerLayout::inline(viewport, ComposerFont::Chat, send)
    }
}
