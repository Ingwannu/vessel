//! What each of Settings' lists holds: its rows (the value in effect
//! checked), the words on its trigger, and the change a row makes.

use vessel_app_kit::assets::Glyph;
use vessel_app_kit::ui::SharedString;
use vessel_app_kit::{ComboHandlers, ComboRow, Leading, Tokens};
use vessel_app_view::connection::MachineKey;
use vessel_app_view::localization::{Number, Translator};
use vessel_app_view::prefs::{
    Alerts, CodeSize, ContentWidth, ConversationDisplay, InterfaceSize, PreferenceChange, SendKey,
    TurnDelivery, send_key_label,
};
use vessel_app_view::{Machine, Reach};

use crate::shell::Shell;

/// One of Settings' lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum List {
    /// The machine the per-machine sections are about.
    Machine,
    /// Which key sends.
    Send,
    /// What Send does while a turn runs.
    Delivery,
    /// The interface's text size.
    Interface,
    /// Code's text size.
    Code,
    /// The conversation's width.
    Width,
    /// How a conversation shows tool calls.
    Display,
    /// How a session's notice is told (ADR 0114).
    Alerts,
}

/// The default send's choices in the order Paseo's list offers them
/// (`sending-section.tsx` `SEND_BEHAVIORS`), the rows and their changes
/// read from the same table.
const DELIVERIES: [TurnDelivery; 3] = [
    TurnDelivery::Interrupt,
    TurnDelivery::Steer,
    TurnDelivery::Queue,
];

/// The platform's main modifier, as the send key's words name it.
pub(crate) const fn primary() -> &'static str {
    if cfg!(target_os = "macos") {
        "⌘"
    } else {
        "Ctrl"
    }
}

/// The machine the per-machine sections are about: the one chosen, else
/// the first in the book.
pub(crate) fn chosen_machine(shell: &Shell) -> Option<&Machine> {
    let machines = &shell.fleet.machines;
    shell
        .areas
        .settings
        .machine
        .as_ref()
        .and_then(|name| machines.iter().find(|machine| &machine.name == name))
        .or_else(|| machines.first())
}

/// The target carried by a rendered machine-picker row.
pub(super) enum MachineChoice {
    Saved {
        key: MachineKey,
        node: Option<vessel_proto::NodeId>,
    },
    Add,
}

fn machine_choices(machines: &[Machine]) -> Vec<MachineChoice> {
    machines
        .iter()
        .map(|machine| MachineChoice::Saved {
            key: MachineKey::from_book(&machine.name),
            node: machine.node,
        })
        .chain(std::iter::once(MachineChoice::Add))
        .collect()
}

pub(super) fn list_handlers(list: List, shell: &Shell) -> ComboHandlers<Shell> {
    // The kit fences old openings. This binds the row within that opening
    // to the saved key from the same render, even if the fleet changes.
    let rendered_machines = if list == List::Machine {
        machine_choices(&shell.fleet.machines)
    } else {
        Vec::new()
    };
    ComboHandlers {
        state: |shell: &mut Shell| &mut shell.areas.settings.list,
        chose: std::rc::Rc::new(move |shell: &mut Shell, index, window, cx| {
            shell.chose_in_list(index, &rendered_machines, window, cx);
        }),
        back: None,
    }
}

impl MachineChoice {
    /// Check the exact saved key. An offline row has no live identity to
    /// compare, but a known replacement must never inherit a queued choice.
    pub(super) fn available_in(&self, machines: &[Machine]) -> bool {
        match self {
            Self::Saved { key, node } => machines.iter().any(|machine| {
                machine.name == key.as_str()
                    && node
                        .zip(machine.node)
                        .is_none_or(|(shown, current)| shown == current)
            }),
            Self::Add => true,
        }
    }
}

/// A machine's dot: ready when it answered, the danger colour when not.
pub(crate) const fn reach_color(machine: &Machine, tokens: &Tokens) -> vessel_app_kit::ui::Hsla {
    match machine.reach {
        Reach::Online => tokens.st_ready,
        Reach::Unreachable(_) => tokens.danger,
    }
}

/// The words on `list`'s trigger: the value in effect.
pub(crate) fn label(list: List, shell: &Shell) -> String {
    let appearance = &shell.prefs.settings.appearance;
    match list {
        List::Machine => chosen_machine(shell).map_or_else(
            || shell.words.settings_frame().machine().to_owned(),
            |machine| machine.name.clone(),
        ),
        List::Send => send_key_label(shell.prefs.settings.composer.send, primary()),
        List::Delivery => shell
            .words
            .general()
            .delivery(shell.prefs.settings.composer.delivery)
            .to_owned(),
        List::Interface => pixel_label(appearance.interface_size.get().into(), shell.words),
        List::Code => pixel_label(appearance.code_size.get().into(), shell.words),
        List::Width => width_label(appearance.content_width, shell.words),
        List::Display => shell
            .words
            .chat()
            .display_choice(appearance.conversation)
            .to_owned(),
        List::Alerts => alerts_label(shell, shell.prefs.settings.notifications.alerts),
    }
}

// Phrase the retained values through the same catalog as their field names.
fn pixel_label(size: u16, words: &Translator) -> String {
    words
        .appearance()
        .pixels(Number::count(size.into()))
        .unwrap_or_else(|_| format!("{size} px"))
}

fn width_label(width: ContentWidth, catalog: &Translator) -> String {
    let words = catalog.appearance();
    match width {
        ContentWidth::Comfortable => words.comfortable().to_owned(),
        ContentWidth::Wide => words.wide().to_owned(),
        ContentWidth::Full => words.full().to_owned(),
        ContentWidth::Pixels(width) => pixel_label(width.get(), catalog),
    }
}

/// A way of telling, in Settings' words (the page's `alertsLabel`).
fn alerts_label(shell: &Shell, alerts: Alerts) -> String {
    let words = shell.words.notifications();
    match alerts {
        Alerts::Off => words.alerts_off(),
        Alerts::System => words.alerts_system(),
        Alerts::Sound => words.alerts_sound(),
        Alerts::SystemAndSound => words.alerts_both(),
    }
    .to_owned()
}

/// The General delivery trigger borrows its cached message, including pseudo
/// labels too long for GPUI's inline-string representation.
pub(super) fn delivery_label(shell: &Shell) -> SharedString {
    SharedString::new_static(
        shell
            .words
            .general()
            .delivery(shell.prefs.settings.composer.delivery),
    )
}

/// `list`'s rows.
pub(crate) fn rows(list: List, shell: &Shell, tokens: &Tokens) -> Vec<ComboRow> {
    let settings = &shell.prefs.settings;
    let appearance = &settings.appearance;
    let row = |label: String, checked: bool| ComboRow {
        checked,
        ..ComboRow::new(label)
    };
    match list {
        List::Machine => {
            let chosen = chosen_machine(shell).map(|machine| machine.name.as_str());
            let mut rows: Vec<ComboRow> = shell
                .fleet
                .machines
                .iter()
                .map(|machine| ComboRow {
                    leading: Some(Leading::Dot(reach_color(machine, tokens))),
                    checked: chosen == Some(machine.name.as_str()),
                    ..ComboRow::new(machine.name.clone())
                })
                .collect();
            rows.push(ComboRow {
                leading: Some(Leading::Glyph(Glyph::Plus)),
                ..ComboRow::new(shell.words.settings_frame().add_machine())
            });
            rows
        }
        List::Send => SendKey::ALL
            .into_iter()
            .map(|key| {
                row(
                    send_key_label(key, primary()),
                    key == settings.composer.send,
                )
            })
            .collect(),
        List::Delivery => DELIVERIES
            .into_iter()
            .map(|delivery| ComboRow {
                checked: delivery == settings.composer.delivery,
                ..ComboRow::new(SharedString::new_static(
                    shell.words.general().delivery(delivery),
                ))
            })
            .collect(),
        List::Interface => InterfaceSize::all()
            .into_iter()
            .map(|size| {
                row(
                    pixel_label(size.get().into(), shell.words),
                    size == appearance.interface_size,
                )
            })
            .collect(),
        List::Code => CodeSize::all()
            .into_iter()
            .map(|size| {
                row(
                    pixel_label(size.get().into(), shell.words),
                    size == appearance.code_size,
                )
            })
            .collect(),
        List::Width => ContentWidth::ALL
            .into_iter()
            .map(|width| {
                row(
                    width_label(width, shell.words),
                    width == appearance.content_width,
                )
            })
            .collect(),
        List::Display => ConversationDisplay::ALL
            .into_iter()
            .map(|display| {
                row(
                    shell.words.chat().display_choice(display).to_owned(),
                    display == appearance.conversation,
                )
            })
            .collect(),
        List::Alerts => Alerts::ALL
            .into_iter()
            .map(|alerts| {
                row(
                    alerts_label(shell, alerts),
                    alerts == settings.notifications.alerts,
                )
            })
            .collect(),
    }
}

/// The change row `index` of `list` makes; `None` for the machine picker
/// (not a preference) or a row that is not there.
pub(crate) fn change(list: List, index: usize) -> Option<PreferenceChange> {
    match list {
        List::Machine => None,
        List::Send => SendKey::ALL.get(index).copied().map(PreferenceChange::Send),
        List::Delivery => DELIVERIES
            .get(index)
            .copied()
            .map(PreferenceChange::Delivery),
        List::Interface => InterfaceSize::all()
            .get(index)
            .copied()
            .map(PreferenceChange::InterfaceSize),
        List::Code => CodeSize::all()
            .get(index)
            .copied()
            .map(PreferenceChange::CodeSize),
        List::Width => ContentWidth::ALL
            .get(index)
            .copied()
            .map(PreferenceChange::ContentWidth),
        List::Display => ConversationDisplay::ALL
            .get(index)
            .copied()
            .map(PreferenceChange::Conversation),
        List::Alerts => Alerts::ALL
            .get(index)
            .copied()
            .map(PreferenceChange::Alerts),
    }
}

#[cfg(test)]
#[path = "choices/language_tests.rs"]
mod language_tests;
