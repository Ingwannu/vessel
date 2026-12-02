//! Provider question projection and the reference's answer encoding.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

use serde::{Deserialize, Serialize};
use vessel_proto::{RawJson, workspace_labels::trim_whitespace};

use super::{Decision, Kind, Permission, Response};

/// A supported user-input form with provider-supplied questions.
#[derive(Deserialize)]
pub struct Form {
    /// Questions in source order.
    pub questions: Vec<Question>,
}

/// A typed question extracted from the original input object.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Question {
    /// The exact key used by the provider's answers map.
    pub header: String,
    /// Text to display to the user.
    pub question: String,
    /// Choices with their exact provider-supplied labels.
    pub options: Vec<OptionLabel>,
    #[serde(default, rename = "multiSelect")]
    selection: SelectionMode,
    #[serde(default)]
    allow_other: bool,
    #[serde(default)]
    is_other: bool,
    #[serde(default)]
    allow_empty: bool,
    #[serde(default, rename = "isSecret")]
    privacy: InputPrivacy,
    /// Prompt for the optional text field.
    pub placeholder: Option<String>,
    /// Provider label for dismissing a form.
    pub dismiss_label: Option<String>,
}

// Paseo keeps compatibility booleans on the wire. The native form uses
// distinct policies for selection and privacy so callers cannot mix them.
#[derive(Default, Deserialize)]
#[serde(from = "bool")]
enum SelectionMode {
    #[default]
    Single,
    Multiple,
}

impl From<bool> for SelectionMode {
    fn from(multiple: bool) -> Self {
        if multiple {
            Self::Multiple
        } else {
            Self::Single
        }
    }
}

#[derive(Default, Deserialize)]
#[serde(from = "bool")]
enum InputPrivacy {
    #[default]
    Ordinary,
    Secret,
}

impl From<bool> for InputPrivacy {
    fn from(secret: bool) -> Self {
        if secret { Self::Secret } else { Self::Ordinary }
    }
}

/// A user-visible option whose exact label also goes back to the daemon.
#[derive(Deserialize)]
pub struct OptionLabel {
    /// Choice text and reply value.
    pub label: String,
    /// Supplemental explanation.
    pub description: Option<String>,
    /// Preview text shown independently of choice selection.
    pub preview: Option<String>,
}

/// A native view reading, checked against the original question before encoding.
#[derive(Default)]
pub struct Answer {
    /// Choice positions, in selection order.
    pub selections: Vec<usize>,
    /// User-entered alternative, when the source permits it.
    pub text: String,
}

impl fmt::Debug for Form {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Form")
            .field("question_count", &self.questions.len())
            .finish_non_exhaustive()
    }
}

impl fmt::Debug for Question {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Question")
            .field("option_count", &self.options.len())
            .field("multi_select", &self.multi_select())
            .finish_non_exhaustive()
    }
}

impl fmt::Debug for OptionLabel {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OptionLabel")
            .finish_non_exhaustive()
    }
}

impl fmt::Debug for Answer {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Answer")
            .field("selection_count", &self.selections.len())
            .finish_non_exhaustive()
    }
}

enum EncodedAnswer {
    Text(String),
    Omit,
}

impl Question {
    /// Whether the provider accepts more than one selected option.
    #[must_use]
    pub const fn multi_select(&self) -> bool {
        matches!(self.selection, SelectionMode::Multiple)
    }

    /// Whether free text must use the masked input.
    #[must_use]
    pub const fn is_secret(&self) -> bool {
        matches!(self.privacy, InputPrivacy::Secret)
    }

    /// Whether the provider accepts free text for this row.
    #[must_use]
    pub fn shows_text(&self) -> bool {
        self.options.is_empty() || self.allow_other || self.is_other
    }

    /// Whether the visible choices and input presence can supply this answer.
    #[must_use]
    pub fn answered(&self, selections: &[usize], has_text: bool) -> bool {
        !selections.is_empty() || (self.shows_text() && (has_text || self.allow_empty))
    }

    fn encoded(&self, value: &Answer) -> Option<EncodedAnswer> {
        if !self.multi_select() && value.selections.len() > 1 {
            return None;
        }
        let mut chosen = BTreeSet::new();
        let mut labels = Vec::new();
        for index in &value.selections {
            if !chosen.insert(*index) {
                return None;
            }
            labels.push(self.options.get(*index)?.label.as_str());
        }
        let text = trim_whitespace(&value.text);
        if self.shows_text() && !text.is_empty() {
            if !self.multi_select() {
                return Some(EncodedAnswer::Text(text.to_owned()));
            }
            labels.push(text);
        }
        if !labels.is_empty() {
            return Some(EncodedAnswer::Text(labels.join(", ")));
        }
        if !self.shows_text() || !self.allow_empty {
            return None;
        }
        Some(if self.options.is_empty() {
            EncodedAnswer::Text(String::new())
        } else {
            EncodedAnswer::Omit
        })
    }
}

impl Permission {
    /// Decode the only supported question schema from the provider's input.
    #[must_use]
    pub fn form(&self) -> Option<Form> {
        if self.kind != Kind::Question {
            return None;
        }
        let form: Form = serde_json::from_str(self.input.as_deref()?.as_text()).ok()?;
        let mut headers = BTreeSet::new();
        (!form.questions.is_empty() && form.questions.iter().all(|row| headers.insert(&row.header)))
            .then_some(form)
    }

    /// Preserve the input's original fields and add the exact typed answers map.
    #[must_use]
    pub fn answer(&self, form: &Form, answers: &[Answer]) -> Option<Response> {
        if self.kind != Kind::Question || answers.len() != form.questions.len() {
            return None;
        }
        let mut input: BTreeMap<String, RawJson> =
            serde_json::from_str(self.input.as_deref()?.as_text()).ok()?;
        drop(input.remove("answers"));
        let mut encoded = BTreeMap::new();
        for (row, answer) in form.questions.iter().zip(answers) {
            if let EncodedAnswer::Text(value) = row.encoded(answer)? {
                drop(encoded.insert(row.header.clone(), value));
            }
        }
        Some(Response(Decision::Allow {
            selected_action_id: None,
            updated_input: Some(UpdatedInput {
                input,
                answers: encoded,
            }),
        }))
    }
}

#[derive(Serialize)]
pub(super) struct UpdatedInput {
    #[serde(flatten)]
    input: BTreeMap<String, RawJson>,
    answers: BTreeMap<String, String>,
}
