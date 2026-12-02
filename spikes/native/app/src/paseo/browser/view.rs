//! The native destination picker and inert workspace document view.

use gpui::{
    AnyElement, Context, Div, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use vessel_app_kit::{TextField, Tokens, Type, TypeExt as _, outline_button, theme::spacing};

use super::{Browser, State, html::Kind};

impl Render for Browser {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let tokens = vessel_app_kit::tokens(cx);
        let neutral = tokens.neutral;
        self.shown_scope = self.scope(cx);
        let connected = self.shown_scope.is_some();
        #[cfg(target_os = "linux")]
        let embedded = Some(self.embedded_controls(&tokens, cx));
        #[cfg(not(target_os = "linux"))]
        let embedded: Option<Div> = None;
        let address = outline_button(
            "paseo-browser-open",
            "Open in Default Browser",
            !self.launch_pending,
            &tokens,
        )
        .on_click(cx.listener(|this, _event, _window, cx| {
            let text = this.address.text(cx);
            this.open_address(&text, cx);
        }));

        let preview = outline_button("paseo-html-preview", "Preview", connected, &tokens).on_click(
            cx.listener(|this, _event, window, cx| {
                let text = this.path_input.text(cx);
                this.preview_input(&text, window, cx);
            }),
        );

        div()
            .size_full()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::S2))
                    .p(px(spacing::S3))
                    .border_b_1()
                    .border_color(neutral.border)
                    .child(
                        div()
                            .type_(Type::Meta)
                            .text_color(neutral.foreground_muted)
                            .child("Browser on this computer"),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(spacing::S2))
                            .items_center()
                            .child(input(&self.address, &tokens, cx))
                            .child(address),
                    )
                    .children(embedded)
                    .children(self.address_status.map(|message| note(message, &tokens))),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::S2))
                    .p(px(spacing::S3))
                    .border_b_1()
                    .border_color(neutral.border)
                    .child(
                        div()
                            .type_(Type::Meta)
                            .text_color(neutral.foreground_muted)
                            .child("Workspace HTML"),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(spacing::S2))
                            .items_center()
                            .child(input(&self.path_input, &tokens, cx))
                            .child(preview),
                    ),
            )
            .child(if connected {
                self.preview_view(&tokens, cx)
            } else {
                note("Select a connected workspace to preview HTML.", &tokens).into_any_element()
            })
    }
}

impl Browser {
    fn preview_view(&self, tokens: &Tokens, cx: &mut Context<'_, Self>) -> AnyElement {
        let ticket = self.preview_ticket;
        if self.current(ticket, cx).is_none() {
            return div().into_any_element();
        }

        let frame = div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .p(px(spacing::S3));
        let back = (!self.history.is_empty()).then(|| {
            outline_button("paseo-html-back", "Back", true, tokens).on_click(
                cx.listener(move |this, _event, window, cx| this.back(ticket, window, cx)),
            )
        });
        let proposed = self.proposed_link.as_ref().map(|url| {
            let selected = url.clone();
            div()
                .min_w_0()
                .flex()
                .items_center()
                .gap(px(spacing::S2))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .type_(Type::Body)
                        .child(url.as_str().to_owned()),
                )
                .child(
                    outline_button(
                        "paseo-html-open-link",
                        "Open Link in Default Browser",
                        !self.launch_pending,
                        tokens,
                    )
                    .on_click(cx.listener(move |this, _event, _window, cx| {
                        this.open_proposed(ticket, &selected, cx);
                    })),
                )
        });
        let frame = frame.children(back).children(proposed);
        match &self.state {
            State::Empty => frame,
            State::Loading => frame.child(note("Reading HTML…", tokens)),
            State::Failed(error) => frame.child(note(error.clone(), tokens)),
            State::Ready(document) => {
                let list =
                    self.list
                        .element(cx.processor(move |this: &mut Self, index, _window, cx| {
                            this.block(ticket, index, &vessel_app_kit::tokens(cx), cx)
                        }));
                frame
                    .children(
                        self.fragment_missing
                            .then(|| note("Link target was not found.", tokens)),
                    )
                    .children(
                        document
                            .truncated
                            .then(|| note("This preview shows part of the document.", tokens)),
                    )
                    .children(
                        document
                            .blocks
                            .is_empty()
                            .then(|| note("No text is available in this document.", tokens)),
                    )
                    .child(div().flex_1().min_h_0().child(list))
            }
        }
        .into_any_element()
    }

    fn block(
        &self,
        ticket: u64,
        index: usize,
        tokens: &Tokens,
        cx: &mut Context<'_, Self>,
    ) -> AnyElement {
        if self.preview_ticket != ticket {
            return div().into_any_element();
        }
        let State::Ready(document) = &self.state else {
            return div().into_any_element();
        };
        let Some(block) = document.blocks.get(index) else {
            return div().into_any_element();
        };
        let mut row = div().w_full().whitespace_normal();
        if block.text.is_empty() {
            return row.into_any_element();
        }
        let text = match block.kind {
            Kind::Heading => {
                row = row.type_(Type::Title);
                block.text.clone()
            }
            Kind::Bullet => format!("• {}", block.text),
            Kind::Code => {
                row = row
                    .type_(Type::Mono)
                    .bg(tokens.neutral.surface2)
                    .p(px(spacing::S2));
                block.text.clone()
            }
            Kind::Text => block.text.clone(),
        };
        row = row.py(px(spacing::S1_5));
        if let Some(link) = block.link.clone() {
            return row
                .id(("paseo-html-link", index))
                .cursor_pointer()
                .underline()
                .child(text)
                .on_click(cx.listener(move |this, _event, window, cx| {
                    this.follow(ticket, &link, window, cx);
                }))
                .into_any_element();
        }
        row.child(text).into_any_element()
    }
}

fn input(field: &TextField, tokens: &Tokens, cx: &mut gpui::App) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .p(px(spacing::S1_5))
        .rounded(px(spacing::S1))
        .border_1()
        .border_color(tokens.neutral.border)
        .child(field.input(tokens, cx))
}

fn note(message: impl Into<gpui::SharedString>, tokens: &Tokens) -> Div {
    div()
        .type_(Type::Meta)
        .text_color(tokens.neutral.foreground_muted)
        .child(message.into())
}
