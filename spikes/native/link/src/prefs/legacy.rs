//! Translate the explicitly selected Paseo app settings document at the
//! boundary. An export can contain the renderer's original `AsyncStorage`
//! keys or be the bare legacy settings object.

use std::fs::{self, File};
use std::io::Read as _;
use std::path::Path;

use serde_json::{Map, Value, json};
use vessel_app_view::prefs::{ContentPixels, ContentWidth};

use crate::preference_store::Problem;

const CURRENT: &str = "@paseo:app-settings";
const LEGACY: &str = "@paseo:settings";
pub(super) const MIGRATIONS: &str = "@paseo:settings-migrations";
const STEER_DEFAULT: &str = "steer-default";
const CONTENT_WIDTH: &str = "contentWidth";
const NEW_RENDERER_KEYS: [&str; 3] = [CONTENT_WIDTH, "notifications", "sidebarPluginRowBadgeItems"];
const MAX_BYTES: u64 = 512 * 1024;

pub(super) struct Imported {
    pub settings: Value,
    pub migrations: Value,
}

pub(super) fn read(path: &Path) -> Result<Imported, Problem> {
    let metadata = fs::metadata(path).map_err(|_read| Problem::ReadImport)?;
    if !metadata.is_file() || metadata.len() > MAX_BYTES {
        return Err(Problem::InvalidImport);
    }
    let mut bytes = Vec::new();
    let _read = File::open(path)
        .map_err(|_read| Problem::ReadImport)?
        .take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_read| Problem::ReadImport)?;
    if !u64::try_from(bytes.len()).is_ok_and(|length| length <= MAX_BYTES) {
        return Err(Problem::InvalidImport);
    }
    decode(serde_json::from_slice(&bytes).map_err(|_decode| Problem::InvalidImport)?)
}

fn object(value: Value) -> Result<Map<String, Value>, Problem> {
    match value {
        Value::Object(fields) => Ok(fields),
        Value::String(text) => {
            serde_json::from_str(&text).map_err(|_decode| Problem::InvalidImport)
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::Array(_) => {
            Err(Problem::InvalidImport)
        }
    }
}

fn decode(value: Value) -> Result<Imported, Problem> {
    let mut envelope = object(value)?;
    let mut migrations = migration_history(envelope.remove(MIGRATIONS));
    let (mut source, is_legacy) = app_settings(envelope)?;
    let settings = translate(&mut source, is_legacy, &mut migrations);
    Ok(Imported {
        settings,
        migrations: json!({ "applied": migrations }),
    })
}

fn app_settings(mut envelope: Map<String, Value>) -> Result<(Map<String, Value>, bool), Problem> {
    let current = envelope.remove(CURRENT);
    let legacy = envelope.remove(LEGACY);
    match (current, legacy) {
        (Some(current), legacy) => match object(current) {
            Ok(fields) => Ok((fields, false)),
            Err(error) => object(legacy.ok_or(error)?).map(|fields| (fields, true)),
        },
        (None, Some(legacy)) => object(legacy).map(|fields| (fields, true)),
        (None, None) if envelope.keys().any(|key| is_app_setting(key)) => {
            // A bare export has no storage key to identify its schema. A
            // marker introduced after the old key keeps its independent font.
            let is_legacy = !NEW_RENDERER_KEYS
                .iter()
                .any(|key| envelope.contains_key(*key));
            Ok((envelope, is_legacy))
        }
        (None, None) => Err(Problem::InvalidImport),
    }
}

fn is_app_setting(key: &str) -> bool {
    NEW_RENDERER_KEYS.contains(&key)
        || matches!(
            key,
            "theme"
                | "pluginThemeId"
                | "language"
                | "sendBehavior"
                | "serviceUrlBehavior"
                | "terminalScrollbackLines"
                | "uiFontFamily"
                | "monoFontFamily"
                | "uiBaseFontSize"
                | "contentFontSize"
                | "codeFontSize"
                | "contentMaxWidth"
                | "syntaxTheme"
                | "workspaceTitleSource"
                | "sidebarWorkspaceTrailing"
                | "sidebarRowItems"
                | "sidebarChecksDisplay"
                | "sidebarNavItems"
                | "sidebarFooterItems"
                | "usage"
                | "autoExpandReasoning"
                | "chatDisplay"
                | "chatOutlineEnabled"
                | "vimKeybindings"
                | "sendShortcut"
                | "filePanelAssociations"
                | "openInSidePane"
                | "pullRequestOpenLocation"
                | "uiFontSize"
                | "compactToolCalls"
                | "toolCallDetailLevel"
                | "manageBuiltInDaemon"
                | "releaseChannel"
        )
}

fn migration_history(value: Option<Value>) -> Vec<String> {
    value
        .and_then(|value| object(value).ok())
        .and_then(|mut fields| fields.remove("applied"))
        .and_then(|value| serde_json::from_value(value).ok())
        .unwrap_or_default()
}

fn translate(old: &mut Map<String, Value>, legacy: bool, migrations: &mut Vec<String>) -> Value {
    let appearance = appearance(old, legacy);
    let composer = composer(old, migrations);
    let mut settings = Map::from_iter([
        ("appearance".into(), appearance),
        ("composer".into(), composer),
    ]);
    for (old_key, key) in [("language", "language"), ("usage", "usage")] {
        if let Some(value) = old.remove(old_key) {
            let _earlier = settings.insert(key.into(), value);
        }
    }
    if let Some(value) = old.remove("terminalScrollbackLines") {
        let _earlier = settings.insert("terminal".into(), json!({ "scrollback": value }));
    }
    if let Some(value) = old.remove("sidebarWorkspaceTrailing") {
        let _earlier = settings.insert("sidebar".into(), json!({ "trailing": value }));
    }
    if !old.is_empty() {
        // Preserve non-equivalent preferences intact until there is an
        // owning native setting. They must not change a host or updater.
        let _earlier = settings.insert("paseo".into(), Value::Object(std::mem::take(old)));
    }
    Value::Object(settings)
}

fn appearance(old: &mut Map<String, Value>, legacy: bool) -> Value {
    let scale = old.remove("uiFontSize");
    let ui_size = old
        .remove("uiBaseFontSize")
        .or_else(|| scaled_size(scale.as_ref()));
    if legacy || !old.contains_key("contentFontSize") {
        let _earlier = old.insert(
            "contentFontSize".into(),
            ui_size.clone().unwrap_or_else(|| json!(14)),
        );
    }
    let mut result = Map::from_iter([
        ("conversation".into(), conversation(old)),
        ("content_width".into(), json!(content_width(old))),
    ]);
    if let Some(size) = ui_size {
        let _earlier = result.insert("interface_size".into(), size);
    }
    if let Some(size) = old.remove("codeFontSize") {
        let _earlier = result.insert("code_size".into(), size);
    }
    if let Some(theme) = old.remove("theme") {
        let _earlier = result.insert(
            "theme".into(),
            renamed(theme, &[("auto", "system"), ("pureBlack", "pure_black")]),
        );
    }
    if let Some(expand) = old.remove("autoExpandReasoning") {
        let _earlier = result.insert("auto_expand_reasoning".into(), expand);
    }
    if let Some(outline) = old.remove("chatOutlineEnabled") {
        let _earlier = result.insert(
            "chat_outline".into(),
            json!(if outline == Value::Bool(false) {
                "hidden"
            } else {
                "shown"
            }),
        );
    }
    Value::Object(result)
}

fn content_width(old: &mut Map<String, Value>) -> ContentWidth {
    let previous = old.remove("contentMaxWidth");
    if let Some(width) = old.get(CONTENT_WIDTH).and_then(stored_width) {
        let _known = old.remove(CONTENT_WIDTH);
        return width;
    }
    // A newer preset can be present even though this build cannot apply
    // it. The opaque export fields preserve it beside the effective width.
    previous
        .as_ref()
        .and_then(numeric_width)
        .unwrap_or_default()
}

fn stored_width(value: &Value) -> Option<ContentWidth> {
    match value.as_str() {
        Some("default") => Some(ContentWidth::Comfortable),
        Some("wide") => Some(ContentWidth::Wide),
        Some("full") => Some(ContentWidth::Full),
        Some(_) => None,
        None => numeric_width(value),
    }
}

fn numeric_width(value: &Value) -> Option<ContentWidth> {
    let width = ContentPixels::from_draft(&value.as_number()?.to_string())?;
    Some(ContentWidth::Pixels(width))
}

fn scaled_size(scale: Option<&Value>) -> Option<Value> {
    // Paseo materialized this on its 14-point desktop base. The input is
    // floored and clamped before applying the scale and rounding half up.
    let scale = scale?
        .as_f64()?
        .floor()
        .clamp(11.0, 24.0)
        .to_string()
        .parse::<u64>()
        .ok()?;
    let points = scale.saturating_mul(14).saturating_add(8).checked_div(16)?;
    Some(Value::from(points))
}

fn conversation(old: &mut Map<String, Value>) -> Value {
    let compact = old.remove("compactToolCalls");
    let detail = old.remove("toolCallDetailLevel");
    if let Some(display) = old.remove("chatDisplay") {
        return renamed(
            display,
            &[
                ("collapseToolCalls", "collapse_tools"),
                ("collapseTurns", "collapse_turns"),
            ],
        );
    }
    let grouped = detail
        .as_ref()
        .and_then(Value::as_str)
        .map_or(compact == Some(Value::Bool(true)), |level| {
            level == "overview"
        });
    json!(if grouped { "collapse_tools" } else { "full" })
}

fn composer(old: &mut Map<String, Value>, migrations: &mut Vec<String>) -> Value {
    let mut delivery = old.remove("sendBehavior").unwrap_or_else(|| json!("steer"));
    if !migrations
        .iter()
        .any(|migration| migration == STEER_DEFAULT)
    {
        if delivery == "interrupt" {
            delivery = json!("steer");
        }
        migrations.push(STEER_DEFAULT.to_owned());
    }
    let send = old.remove("sendShortcut").unwrap_or_else(|| json!("enter"));
    json!({ "delivery": delivery, "send": renamed(send, &[("mod-enter", "mod_enter")]) })
}

fn renamed(value: Value, names: &[(&str, &str)]) -> Value {
    names
        .iter()
        .find(|(old, _)| value.as_str() == Some(*old))
        .map_or_else(|| value, |(_, new)| json!(new))
}
