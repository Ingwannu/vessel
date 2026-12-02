//! The retained GPUI schedule form preserves cadence and optional launch
//! settings when a user changes only one part of an existing definition.
use gpui::{Context, Window};
use vessel_app_kit::{Editability, TextField};
use vessel_app_link::paseo::schedules::{
    AgentConfig, AgentPatch, Cadence, Create, Isolation, Summary, Target, Update,
};

use super::{Action, Schedules};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum CadenceKind {
    Cron,
    Interval,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Destination {
    NewAgent,
    ExistingAgent,
}

pub(super) struct Editor {
    original: Option<Summary>,
    pub(super) fields: Fields,
    pub(super) cadence: CadenceKind,
    pub(super) destination: Destination,
    pub(super) isolation: Isolation,
    pub(super) archive: bool,
    pub(super) run_now: bool,
}

pub(super) struct Fields {
    pub(super) name: TextField,
    pub(super) prompt: TextField,
    pub(super) cron: TextField,
    pub(super) zone: TextField,
    pub(super) interval: TextField,
    pub(super) max_runs: TextField,
    pub(super) expiry: TextField,
    pub(super) agent: TextField,
    pub(super) provider: TextField,
    pub(super) cwd: TextField,
    pub(super) model: TextField,
    pub(super) mode: TextField,
    pub(super) thinking: TextField,
}

impl Schedules {
    pub(super) fn open_editor(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        if !self.can_write() {
            return;
        }
        let selection = self.page.selection.read(cx);
        let cwd = selection.workspace_cwd.clone().unwrap_or_default();
        let agent = selection.agent_id.clone().unwrap_or_default();
        self.form = Some(Editor::new(
            self.detail.as_ref().map(|detail| detail.summary.clone()),
            &cwd,
            &agent,
            window,
            cx,
        ));
        self.error = None;
        cx.notify();
    }

    pub(super) fn submit(&mut self, cx: &mut Context<'_, Self>) {
        if !self.can_write() {
            return;
        }
        let Some(form) = &self.form else {
            return;
        };
        match form.action(cx) {
            Ok(Some(action)) => self.start(action, cx),
            Ok(None) => {
                self.form = None;
                self.error = None;
                cx.notify();
            }
            Err(error) => {
                self.error = Some(error.to_owned());
                cx.notify();
            }
        }
    }

    pub(super) fn close_editor(&mut self, cx: &mut Context<'_, Self>) {
        self.form = None;
        self.error = None;
        cx.notify();
    }
}

impl Editor {
    fn new(
        original: Option<Summary>,
        cwd: &str,
        agent: &str,
        window: &mut Window,
        cx: &mut Context<'_, Schedules>,
    ) -> Self {
        let fields = Fields::new(window, cx);
        let mut editor = Self {
            original: None,
            fields,
            cadence: CadenceKind::Cron,
            destination: Destination::NewAgent,
            isolation: Isolation::Local,
            archive: true,
            run_now: false,
        };
        editor.fields.cron.set_text("0 9 * * *", window, cx);
        editor.fields.zone.set_text("UTC", window, cx);
        editor.fields.interval.set_text("3600000", window, cx);
        editor.fields.cwd.set_text(cwd, window, cx);
        editor.fields.agent.set_text(agent, window, cx);
        if let Some(original) = original {
            editor.fill(&original, window, cx);
            editor.original = Some(original);
        }
        editor
    }

    pub(super) fn hold(&self, pending: bool, cx: &mut gpui::App) {
        let fields = &self.fields;
        let editability = if pending {
            Editability::ReadOnly
        } else {
            Editability::Editable
        };
        for field in [
            &fields.name,
            &fields.prompt,
            &fields.cron,
            &fields.zone,
            &fields.interval,
            &fields.max_runs,
            &fields.expiry,
            &fields.agent,
            &fields.provider,
            &fields.cwd,
            &fields.model,
            &fields.mode,
            &fields.thinking,
        ] {
            field.set_editability(editability, cx);
        }
    }

    pub(super) fn is_new(&self) -> bool {
        self.original.is_none()
    }

    fn fill(&mut self, summary: &Summary, window: &mut Window, cx: &mut Context<'_, Schedules>) {
        let fields = &self.fields;
        fields
            .name
            .set_text(summary.name.as_deref().unwrap_or_default(), window, cx);
        fields.prompt.set_text(&summary.prompt, window, cx);
        fields.expiry.set_text(
            summary.expires_at.as_deref().unwrap_or_default(),
            window,
            cx,
        );
        if let Some(max_runs) = summary.max_runs {
            fields.max_runs.set_text(&max_runs.to_string(), window, cx);
        }
        match &summary.cadence {
            Cadence::Every { every_ms } => {
                self.cadence = CadenceKind::Interval;
                fields.interval.set_text(&every_ms.to_string(), window, cx);
            }
            Cadence::Cron {
                expression,
                timezone,
            } => {
                fields.cron.set_text(expression, window, cx);
                fields
                    .zone
                    .set_text(timezone.as_deref().unwrap_or_default(), window, cx);
            }
        }
        match &summary.target {
            Target::Agent { agent_id } => {
                self.destination = Destination::ExistingAgent;
                fields.agent.set_text(agent_id, window, cx);
            }
            Target::NewAgent { config } => {
                self.isolation = config.isolation.unwrap_or_default();
                self.archive = config.archive_on_finish.unwrap_or(true);
                for (field, value) in [
                    (&fields.provider, Some(config.provider.as_str())),
                    (&fields.cwd, Some(config.cwd.as_str())),
                    (&fields.model, config.model.as_deref()),
                    (&fields.mode, config.mode_id.as_deref()),
                    (&fields.thinking, config.thinking_option_id.as_deref()),
                ] {
                    field.set_text(value.unwrap_or_default(), window, cx);
                }
            }
        }
    }

    fn action(&self, cx: &gpui::App) -> Result<Option<Action>, &'static str> {
        let name = optional(&self.fields.name, cx);
        let prompt = self.fields.prompt.text(cx);
        if prompt.trim().is_empty() {
            return Err("Enter a prompt.");
        }
        let cadence = self.read_cadence(cx)?;
        let max_runs = optional(&self.fields.max_runs, cx)
            .map(|text| positive(&text, "Enter a positive whole number for Max runs."))
            .transpose()?;
        let expires_at = optional(&self.fields.expiry, cx);
        if expires_at
            .as_deref()
            .is_some_and(|text| chrono::DateTime::parse_from_rfc3339(text).is_err())
            && self
                .original
                .as_ref()
                .and_then(|summary| summary.expires_at.as_ref())
                != expires_at.as_ref()
        {
            return Err("Enter an RFC 3339 expiry, such as 2027-01-01T00:00:00Z.");
        }

        let values = Draft {
            name,
            prompt,
            cadence,
            max_runs,
            expires_at,
        };
        if let Some(summary) = &self.original {
            return self.update(summary, values, cx);
        }
        let target = match self.destination {
            Destination::ExistingAgent => Target::Agent {
                agent_id: required(&self.fields.agent, "Enter an existing agent ID.", cx)?,
            },
            Destination::NewAgent => Target::NewAgent {
                config: self.read_config(cx)?,
            },
        };
        Ok(Some(Action::Create(Create {
            name: values.name,
            prompt: values.prompt,
            cadence: values.cadence,
            target,
            max_runs: values.max_runs,
            expires_at: values.expires_at,
            run_on_create: self.run_now,
        })))
    }

    fn update(
        &self,
        summary: &Summary,
        values: Draft,
        cx: &gpui::App,
    ) -> Result<Option<Action>, &'static str> {
        let patch = Update {
            name: changed(&summary.name, values.name),
            prompt: changed(&summary.prompt, values.prompt),
            cadence: changed(&summary.cadence, values.cadence),
            max_runs: changed(&summary.max_runs, values.max_runs),
            expires_at: changed(&summary.expires_at, values.expires_at),
            new_agent_config: match &summary.target {
                Target::Agent { .. } => None,
                Target::NewAgent { config } => self.config_patch(config, cx)?,
            },
        };
        Ok((patch.name.is_some()
            || patch.prompt.is_some()
            || patch.cadence.is_some()
            || patch.max_runs.is_some()
            || patch.expires_at.is_some()
            || patch.new_agent_config.is_some())
        .then(|| Action::Update(summary.id.clone(), patch)))
    }

    fn config_patch(
        &self,
        original: &AgentConfig,
        cx: &gpui::App,
    ) -> Result<Option<AgentPatch>, &'static str> {
        let config = self.read_config(cx)?;
        let patch = AgentPatch {
            provider: changed(&original.provider, config.provider),
            cwd: changed(&original.cwd, config.cwd),
            model: changed(&original.model, config.model),
            mode_id: changed(&original.mode_id, config.mode_id),
            thinking_option_id: changed(&original.thinking_option_id, config.thinking_option_id),
            archive_on_finish: changed(&original.archive_on_finish.unwrap_or(true), self.archive),
            isolation: changed(&original.isolation.unwrap_or_default(), self.isolation),
        };
        Ok((patch.provider.is_some()
            || patch.cwd.is_some()
            || patch.model.is_some()
            || patch.mode_id.is_some()
            || patch.thinking_option_id.is_some()
            || patch.archive_on_finish.is_some()
            || patch.isolation.is_some())
        .then_some(patch))
    }

    fn read_config(&self, cx: &gpui::App) -> Result<AgentConfig, &'static str> {
        Ok(AgentConfig {
            provider: required(&self.fields.provider, "Enter a daemon provider ID.", cx)?,
            cwd: required(
                &self.fields.cwd,
                "Enter a working directory on this host.",
                cx,
            )?,
            model: optional(&self.fields.model, cx),
            mode_id: optional(&self.fields.mode, cx),
            thinking_option_id: optional(&self.fields.thinking, cx),
            archive_on_finish: Some(self.archive),
            isolation: Some(self.isolation),
        })
    }

    fn read_cadence(&self, cx: &gpui::App) -> Result<Cadence, &'static str> {
        match self.cadence {
            CadenceKind::Cron => {
                let expression = required(&self.fields.cron, "Enter a cron expression.", cx)?;
                let timezone = optional(&self.fields.zone, cx).or_else(|| {
                    // Omitting a previously explicit timezone preserves it in the TS
                    // daemon, so a cleared input must send the default explicitly.
                    matches!(
                        self.original.as_ref().map(|summary| &summary.cadence),
                        Some(Cadence::Cron {
                            timezone: Some(_),
                            ..
                        })
                    )
                    .then(|| "UTC".to_owned())
                });
                Ok(Cadence::Cron {
                    expression,
                    timezone,
                })
            }
            CadenceKind::Interval => Ok(Cadence::Every {
                every_ms: positive(
                    &self.fields.interval.text(cx),
                    "Enter a positive interval in milliseconds.",
                )?,
            }),
        }
    }
}

struct Draft {
    name: Option<String>,
    prompt: String,
    cadence: Cadence,
    max_runs: Option<u64>,
    expires_at: Option<String>,
}

impl Fields {
    fn new(window: &mut Window, cx: &mut Context<'_, Schedules>) -> Self {
        let prompt = TextField::form_multiline(
            "What should the agent do each run?",
            |_, _, _, _| {},
            window,
            cx,
        );
        prompt.set_accessible_label("Prompt", cx);
        Self {
            prompt,
            name: field("Name", "Optional", window, cx),
            cron: field("Cron expression", "0 9 * * *", window, cx),
            zone: field("Time zone", "UTC", window, cx),
            interval: field("Interval in milliseconds", "3600000", window, cx),
            max_runs: field("Max runs", "Unlimited", window, cx),
            expiry: field("Expiry", "Optional RFC 3339 timestamp", window, cx),
            agent: field("Agent ID", "Existing agent ID on this host", window, cx),
            provider: field("Provider", "Provider ID, e.g. codex", window, cx),
            cwd: field(
                "Working directory",
                "Absolute path on this host",
                window,
                cx,
            ),
            model: field("Model", "Provider default", window, cx),
            mode: field("Mode", "Provider default", window, cx),
            thinking: field("Thinking option", "Provider default", window, cx),
        }
    }
}

fn field(
    label: &str,
    placeholder: &str,
    window: &mut Window,
    cx: &mut Context<'_, Schedules>,
) -> TextField {
    let input = TextField::new(placeholder, |_, _, _, _| {}, window, cx);
    input.set_accessible_label(label, cx);
    input
}

fn optional(field: &TextField, cx: &gpui::App) -> Option<String> {
    let text = field.text(cx);
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

fn required(
    field: &TextField,
    error: &'static str,
    cx: &gpui::App,
) -> Result<String, &'static str> {
    optional(field, cx).ok_or(error)
}

fn positive(text: &str, error: &'static str) -> Result<u64, &'static str> {
    // The daemon represents integer fields with JavaScript numbers. Reject
    // values that would round on receipt instead of saving a different rule.
    const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;
    text.trim()
        .parse::<u64>()
        .ok()
        .filter(|number| (1..=MAX_SAFE_INTEGER).contains(number))
        .ok_or(error)
}

fn changed<T: PartialEq>(old: &T, new: T) -> Option<T> {
    (old != &new).then_some(new)
}
