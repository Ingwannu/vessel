//! The kit paints the secret as a temporary QR and never receives the link text.

use gpui::{
    Context, Div, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use vessel_app_kit::{Tokens, flow_sheet::flow_error, outline_button, qr, theme::spacing, tokens};
use vessel_app_link::paseo::host_setup::RELAY_SECURITY_DOCS;

use super::{Action, PairDevice, State};

impl Render for PairDevice {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let tokens = tokens(cx);
        let view = div()
            .flex()
            .flex_col()
            .gap(px(spacing::S3))
            .id("paseo-pair-device")
            .child("Pair a device");
        match &self.state {
            State::Connecting => view.child("Connecting to the selected host…"),
            State::Offline => view
                .child(flow_error("Host disconnected. Reconnect to request a new offer.", &tokens))
                .child(outline_button("paseo-pair-retry-connection", "Retry", true, &tokens)
                    .on_click(cx.listener(|this, _, _, _| this.retry_connection()))),
            State::Loading => view.child("Loading the host’s pairing offer…"),
            State::Consent => view.child(Self::consent(None, &tokens, cx)),
            State::NeedsEndpoint => view
                .child("Configure a relay endpoint on this host to create a pairing offer.")
                .child(relay_docs(&tokens)),
            State::UpdateRequired => view
                .child("Update the selected host to use device pairing.")
                .child(relay_docs(&tokens)),
            State::Unavailable => view
                .child("The selected host did not provide a pairing offer.")
                .child(Self::retry(&tokens, cx)),
            State::Declined => view.child(
                outline_button("paseo-pair-reopen", "Pair a device", true, &tokens)
                    .on_click(cx.listener(|this, _, _, cx| this.reopen(cx))),
            ),
            State::Offer { matrix, .. } => view
                .child("Scan this code on the device you trust, or copy the pairing link.")
                .child("Treat this pairing link like a password. Share it only with devices you trust.")
                .children(matrix.as_ref().map(|matrix| {
                    qr::qr(matrix.side(), matrix.dark(), px(qr::PAIRING_SIZE))
                        .id("paseo-pair-qr")
                        .role(gpui::Role::Image)
                        .aria_label("Pairing QR code")
                }))
                .child(
                    outline_button("paseo-pair-copy", "Copy pairing link", true, &tokens)
                        .debug_selector(|| "paseo-pair-copy".to_owned())
                        .on_click(cx.listener(|this, _, _, cx| this.copy(cx))),
                ),
            State::Failed {
                error,
                action: Action::Enable,
            } => view.child(Self::consent(Some(&error.to_string()), &tokens, cx)),
            State::Failed {
                error,
                action: Action::Read,
            } => view
                .child(flow_error(error.to_string(), &tokens))
                .child(Self::retry(&tokens, cx)),
        }
    }
}

impl PairDevice {
    fn consent(error: Option<&str>, tokens: &Tokens, cx: &Context<'_, Self>) -> Div {
        let action = if error.is_some() {
            "Retry enable relay"
        } else {
            "Enable relay"
        };
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::S2))
            .child("Enable relay?")
            .child(
                "The selected host will connect to its configured relay so a device can reach it.",
            )
            .child(relay_docs(tokens))
            .children(error.map(|error| flow_error(error.to_owned(), tokens)))
            .child(
                outline_button("paseo-pair-enable", action, true, tokens)
                    .debug_selector(|| "paseo-pair-enable".to_owned())
                    .on_click(cx.listener(|this, _, _, cx| this.start(Action::Enable, cx))),
            )
            .child(
                outline_button("paseo-pair-decline", "Not now", true, tokens)
                    .debug_selector(|| "paseo-pair-decline".to_owned())
                    .on_click(cx.listener(|this, _, _, cx| this.decline(cx))),
            )
    }

    fn retry(tokens: &Tokens, cx: &Context<'_, Self>) -> gpui::Stateful<Div> {
        outline_button("paseo-pair-retry", "Retry", true, tokens)
            .on_click(cx.listener(|this, _, _, cx| this.retry_offer(cx)))
    }
}

fn relay_docs(tokens: &Tokens) -> gpui::Stateful<Div> {
    outline_button(
        "paseo-pair-security-docs",
        "Relay security documentation",
        true,
        tokens,
    )
    .on_click(|_, _, cx| cx.open_url(RELAY_SECURITY_DOCS))
}
