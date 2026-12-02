//! A declared settings choice uses the screen's original connection and
//! catalogue declaration. The View owns document revisions and pending replies.

use vessel_app_kit::theme::spacing;
#[cfg(test)]
use vessel_app_kit::ui::InteractiveElement as _;
use vessel_app_kit::ui::{
    AnyElement, Context, IntoElement as _, ParentElement as _, StatefulInteractiveElement as _,
    Styled as _, div, px,
};
use vessel_app_kit::{
    ButtonKind, ButtonState, ControlSizing, Tokens, Type, TypeExt as _, button_with_kind_at, choice,
};
use vessel_app_link::plugins::Answer;
use vessel_app_view::connection::ConnectionContext;
use vessel_app_view::devices::Ticket;
use vessel_app_view::plugins::{
    Call, DeclaredSettingsScreen, Document, DocumentIssue, problem_words,
};
use vessel_proto::plugins::{Caption, ContributionId, PLUGIN_SETTINGS_PROTOCOL};

use super::control_id;
use super::controls::Scope;
use crate::routes::Route;
use crate::shell::Shell;

pub(super) fn admission(
    shell: &Shell,
    screen: &DeclaredSettingsScreen,
) -> Option<ConnectionContext> {
    let machine = shell
        .fleet
        .online()
        .find(|machine| machine.name == screen.at.machine.as_str())?;
    let connection = machine.connection_context()?;
    (machine.protocol? >= PLUGIN_SETTINGS_PROTOCOL?
        && connection.node() == screen.installation.node)
        .then_some(connection)
}

fn on_original_connection(shell: &Shell, document: &Document) -> bool {
    shell
        .areas
        .plugin_screen
        .settings
        .as_ref()
        .and_then(|screen| admission(shell, screen))
        .as_ref()
        == Some(document.connection())
}

fn live_document(shell: &Shell, identity: Ticket) -> bool {
    let area = &shell.areas.plugin_screen;
    shell.route == Route::Plugin
        && area.document.as_ref().is_some_and(|document| {
            document.identity() == identity && on_original_connection(shell, document)
        })
        && area.found(&shell.areas.plugin_catalogs).is_some()
}

impl Shell {
    pub(super) fn plugin_document_read(&mut self, identity: Ticket, cx: &mut Context<'_, Self>) {
        self.plugin_document_request(identity, None, cx);
    }

    fn plugin_document_request(
        &mut self,
        identity: Ticket,
        chosen: Option<&ContributionId>,
        cx: &mut Context<'_, Self>,
    ) {
        if !live_document(self, identity) {
            return;
        }
        let Some(ticket) = self.areas.plugin_catalogs.document_ticket() else {
            return;
        };
        let Some(document) = self.areas.plugin_screen.document.as_mut() else {
            return;
        };
        let request = match chosen {
            None => document.read(ticket),
            Some(choice) => document.save(ticket, choice),
        };
        if let Some(request) = request {
            let machine = document.connection().machine().clone();
            self.plugin_catalog_calls(vec![(machine, Call { ticket, request })]);
            cx.notify();
        }
    }

    /// Check this screen's unique pending identity before using a catalog event.
    pub(crate) fn plugin_document_waits(&self, answer: &Answer) -> bool {
        self.areas
            .plugin_screen
            .document
            .as_ref()
            .is_some_and(|document| {
                document.awaits(answer.ticket) && document.connection().machine() == &answer.machine
            })
    }

    /// Settle a response for the original admission. While the catalog is
    /// refreshing, retain the result but recheck the declaration before rendering.
    pub(crate) fn plugin_document_answer(&mut self, answer: Answer, cx: &mut Context<'_, Self>) {
        let Some(document) = self.areas.plugin_screen.document.as_ref() else {
            return;
        };
        if on_original_connection(self, document)
            && let Some(document) = self.areas.plugin_screen.document.as_mut()
        {
            document.answered(answer.ticket, answer.result);
            cx.notify();
        }
    }
}

pub(super) fn render(
    shell: &Shell,
    control: &ContributionId,
    label: &str,
    hint: Option<&Caption>,
    scope: &Scope<'_>,
    tokens: &Tokens,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    let document = shell.areas.plugin_screen.document.as_ref()?;
    let binding = document.binding();
    if &binding.control != control {
        return None;
    }
    let live = scope.may_invoke && on_original_connection(shell, document);
    let current = document.selected();
    let identity = document.identity();
    let editable = live && document.can_edit();
    let reload = reload(
        shell,
        identity,
        live && !document.reading() && !document.saving(),
        scope,
        tokens,
        cx,
    );
    let pills = binding.options.iter().map(|option| {
        let picked = option.id.clone();
        let mut pill = choice(
            control_id("settings-choice", &picked),
            option.title.as_str().to_owned(),
            current.as_deref() == Some(picked.as_str()),
            tokens,
        );
        #[cfg(test)]
        {
            let selector = control_id("settings-choice", &picked);
            pill = pill.debug_selector(move || selector.to_string());
        }
        if editable {
            pill = pill.on_click(cx.listener(move |shell, _event, _window, cx| {
                shell.plugin_document_request(identity, Some(&picked), cx);
            }));
        } else {
            pill = pill.opacity(0.5);
        }
        pill
    });
    Some(
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::S2))
            .child(div().type_(Type::Label).child(label.to_owned()))
            .children(hint.map(|hint| super::muted_owned(hint.as_str().to_owned(), tokens)))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(spacing::S2))
                    .children(pills),
            )
            .children(
                status(shell, document, live).map(|message| super::muted_owned(message, tokens)),
            )
            .child(div().flex().child(reload))
            .into_any_element(),
    )
}

fn status(shell: &Shell, document: &Document, live: bool) -> Option<String> {
    let words = shell.words.plugins();
    if !live {
        return Some(words.screen_offline().to_owned());
    }
    if document.reading() {
        return Some(words.document_loading().to_owned());
    }
    if document.saving() {
        return Some(words.document_saving().to_owned());
    }
    document.issue().map(|issue| match issue {
        DocumentIssue::Document(error) => error.as_str().to_owned(),
        DocumentIssue::Transport(problem) => problem_words(words, problem),
        DocumentIssue::Invalid => words.document_invalid().to_owned(),
    })
}

fn reload(
    shell: &Shell,
    identity: Ticket,
    enabled: bool,
    scope: &Scope<'_>,
    tokens: &Tokens,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    let state = if enabled {
        ButtonState::Enabled
    } else {
        ButtonState::Disabled
    };
    let mut button = button_with_kind_at(
        "plugin-settings-document-reload",
        shell.words.plugins().document_reload(),
        ButtonKind::Secondary,
        state,
        ControlSizing::from_compact(scope.compact),
        tokens,
    );
    #[cfg(test)]
    {
        button = button.debug_selector(|| "plugin-settings-document-reload".to_owned());
    }
    if enabled {
        button = button.on_click(cx.listener(move |shell, _event, _window, cx| {
            shell.plugin_document_read(identity, cx);
        }));
    }
    button.into_any_element()
}
