//! Answer edits belong to one displayed request independently of the chat draft.

use gpui::{AnyElement, App, Context, Window};
use vessel_app_kit::{
    Editability, TextField, Tokens,
    field::{FieldId, SecretEdit, SecretField, SecretFieldContent, SecretInput, SecretPresence},
};
use vessel_app_link::paseo::composer::interaction::{Answer, Form, Permission, Question, Response};

use vessel_proto::workspace_labels::trim_whitespace;

use super::Composer;

pub(super) struct QuestionDraft {
    pub(super) form: Form,
    pub(super) inputs: Vec<Input>,
}

pub(super) struct Input {
    field: Option<Editor>,
    pub(super) selected: Vec<usize>,
}

enum Editor {
    Plain(TextField),
    Protected {
        field: SecretField,
        value: Option<SecretInput>,
    },
}

impl Input {
    fn new(row: &Question, window: &mut Window, cx: &mut Context<'_, Composer>) -> Self {
        let field = row.shows_text().then(|| {
            let placeholder = row.placeholder.as_deref().unwrap_or("Type an answer");
            if row.is_secret() {
                let field = SecretField::new(
                    SecretFieldContent {
                        label: row.question.clone().into(),
                        empty: placeholder.to_owned().into(),
                        set: "".into(),
                        presence: SecretPresence::Absent,
                    },
                    |_, _, _, _, _| {},
                    Composer::secret_changed,
                    window,
                    cx,
                );
                Editor::Protected { field, value: None }
            } else {
                let field = TextField::form_multiline(placeholder, |_, _, _, _| {}, window, cx);
                // The question's footer is its explicit approval path.
                field.on_edit(|_, _, cx| cx.notify(), window, cx);
                Editor::Plain(field)
            }
        });
        Self {
            field,
            selected: Vec::new(),
        }
    }

    pub(super) fn element(
        &self,
        tokens: &Tokens,
        compact: bool,
        cx: &mut App,
    ) -> Option<AnyElement> {
        self.field.as_ref().map(|editor| match editor {
            Editor::Plain(field) => field.element(tokens, compact, cx),
            Editor::Protected { field, .. } => field.element(tokens, compact, cx),
        })
    }

    pub(super) fn has_text(&self, cx: &App) -> bool {
        match self.field.as_ref() {
            Some(Editor::Plain(field)) => !trim_whitespace(&field.text(cx)).is_empty(),
            Some(Editor::Protected { value, .. }) => value.is_some(),
            None => false,
        }
    }

    fn clear(&mut self, window: &mut Window, cx: &mut App) {
        match self.field.as_mut() {
            Some(Editor::Plain(field)) => field.clear(window, cx),
            Some(Editor::Protected { field, value }) => {
                *value = None;
                field.clear(window, cx);
            }
            None => {}
        }
    }

    fn take_answer(&mut self, window: &mut Window, cx: &mut App) -> Answer {
        let text = match self.field.as_mut() {
            Some(Editor::Plain(field)) => field.text(cx),
            Some(Editor::Protected { field, value }) => {
                field.clear(window, cx);
                // Only the explicit submit callback takes the masked candidate.
                value
                    .take()
                    .map_or_else(String::new, SecretInput::into_value)
            }
            None => String::new(),
        };
        Answer {
            selections: self.selected.clone(),
            text,
        }
    }
}

impl QuestionDraft {
    pub(super) fn new(
        permission: &Permission,
        window: &mut Window,
        cx: &mut Context<'_, Composer>,
    ) -> Option<Self> {
        let form = permission.form()?;
        let inputs = form
            .questions
            .iter()
            .map(|row| Input::new(row, window, cx))
            .collect();
        Some(Self { form, inputs })
    }

    pub(super) fn lock(&mut self, window: &mut Window, cx: &mut App) {
        for editor in self
            .inputs
            .iter_mut()
            .filter_map(|input| input.field.as_mut())
        {
            match editor {
                Editor::Plain(field) => field.set_editability(Editability::ReadOnly, cx),
                Editor::Protected { field, value } => {
                    *value = None;
                    field.clear(window, cx);
                    field.set_editability(Editability::ReadOnly, cx);
                }
            }
        }
    }

    pub(super) fn ready(&self, cx: &App) -> bool {
        self.form
            .questions
            .iter()
            .zip(&self.inputs)
            .all(|(row, input)| row.answered(&input.selected, input.has_text(cx)))
    }

    pub(super) fn take_response(
        &mut self,
        permission: &Permission,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Response> {
        if !self.ready(cx) {
            return None;
        }
        let values: Vec<_> = self
            .inputs
            .iter_mut()
            .map(|input| input.take_answer(window, cx))
            .collect();
        permission.answer(&self.form, &values)
    }

    pub(super) fn toggle(
        &mut self,
        question: usize,
        choice: usize,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(row) = self.form.questions.get(question) else {
            return;
        };
        let Some(input) = self.inputs.get_mut(question) else {
            return;
        };
        if row.options.get(choice).is_none() {
            return;
        }
        if let Some(index) = input
            .selected
            .iter()
            .position(|selected| *selected == choice)
        {
            let _removed = input.selected.remove(index);
        } else {
            if !row.multi_select() {
                input.selected.clear();
            }
            input.selected.push(choice);
        }
        if !row.multi_select() {
            input.clear(window, cx);
        }
    }
}

impl Composer {
    fn secret_changed(&mut self, origin: FieldId, edit: SecretEdit, cx: &mut Context<'_, Self>) {
        let Some(source) = self.controls.visible.as_ref() else {
            return;
        };
        if !self.admits_control(source) {
            return;
        }
        let editors = self
            .controls
            .cards
            .iter_mut()
            .filter(|card| card.outcome.is_none())
            .filter_map(|card| card.question.as_mut())
            .flat_map(|draft| draft.inputs.iter_mut())
            .filter_map(|input| input.field.as_mut());
        for editor in editors {
            if let Editor::Protected { field, value } = editor
                && field.id() == origin
            {
                *value = match edit {
                    SecretEdit::Unchanged => None,
                    SecretEdit::Replace(candidate) => Some(candidate),
                };
                cx.notify();
                return;
            }
        }
    }
}
