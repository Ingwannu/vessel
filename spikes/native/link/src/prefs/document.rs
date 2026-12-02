//! Keep forward-compatible data at the file boundary. The typed preferences
//! still decide what the app can show, validate, and change.

use std::fs;
use std::path::Path;
use std::sync::Mutex;

use serde_json::{Map, Value};
use vessel_app_view::prefs::{PreferenceChange, Preferences};

use super::{Prefs, legacy};
use crate::LinkError;
use crate::preference_store::{Action, Problem};

const SETTINGS: &str = "settings";
type Fields = Map<String, Value>;

// The actor already orders its commands. This also keeps the temporary
// writer and its read–modify–write together across same-process windows.
static WRITER: Mutex<()> = Mutex::new(());

#[derive(Clone, Copy)]
pub(super) enum Scope {
    All,
    Remembered,
}

fn read(path: &Path) -> Result<Value, Problem> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_decode| Problem::ReadCurrent),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Value::Object(Map::new())),
        Err(_) => Err(Problem::ReadCurrent),
    }
}

fn typed(raw: &Value) -> Result<Prefs, Problem> {
    if !raw.is_object() {
        return Err(Problem::ReadCurrent);
    }
    serde_json::from_value(raw.clone()).map_err(|_decode| Problem::ReadCurrent)
}

pub(super) fn save(path: &Path, prefs: &Prefs, scope: Scope) -> Result<(), LinkError> {
    save_changes(path, prefs, scope)
        .map_err(|problem| LinkError::Io(format!("app preferences: {problem:?}")))
}

pub(super) fn change(path: &Path, change: &PreferenceChange) -> Result<Preferences, LinkError> {
    apply_change(path, change)
        .map_err(|problem| LinkError::Io(format!("app preferences: {problem:?}")))
}

fn apply_change(path: &Path, change: &PreferenceChange) -> Result<Preferences, Problem> {
    // The local desktop may have several entry points. Change a single
    // field against the latest file so another window's edit is retained.
    let _guard = WRITER.lock().map_err(|_poisoned| Problem::Write)?;
    let mut raw = read(path)?;
    let mut prefs = typed(&raw)?;
    let before = serde_json::to_value(&prefs).map_err(|_encode| Problem::ReadCurrent)?;
    prefs.prefer(change).map_err(|_refused| Problem::Write)?;
    let after = serde_json::to_value(&prefs).map_err(|_encode| Problem::Write)?;
    merge(&mut raw, Some(&before), Some(&after));
    write(path, &raw)?;
    Ok(prefs.settings)
}

fn save_changes(path: &Path, prefs: &Prefs, scope: Scope) -> Result<(), Problem> {
    let _guard = WRITER.lock().map_err(|_poisoned| Problem::Write)?;
    let mut raw = read(path)?;
    let before = typed(&raw)?;
    let before = serde_json::to_value(before).map_err(|_encode| Problem::ReadCurrent)?;
    let mut after = serde_json::to_value(prefs).map_err(|_encode| Problem::Write)?;
    if matches!(scope, Scope::Remembered)
        && let Some(settings) = before.get(SETTINGS)
        && let Some(fields) = after.as_object_mut()
    {
        let _earlier = fields.insert(SETTINGS.into(), settings.clone());
    }
    merge(&mut raw, Some(&before), Some(&after));
    write(path, &raw)
}

/// Compare known values independently of their on-disk encodings. When a
/// known map entry is removed, only its recognized data goes with it. This
/// protects newer siblings, unknown enum spellings, and fields with no
/// representation in this build even when an optional section disappears.
fn merge(raw: &mut Value, before: Option<&Value>, after: Option<&Value>) {
    if before == after {
        return;
    }

    let before_object = before.and_then(Value::as_object);
    let after_object = after.and_then(Value::as_object);
    if let Some(current) = raw.as_object_mut()
        && (before_object.is_some() || after_object.is_some())
        && before.is_none_or(Value::is_object)
        && after.is_none_or(Value::is_object)
    {
        merge_fields(current, before_object, after_object);
    } else {
        *raw = after.cloned().unwrap_or(Value::Null);
    }
}

fn merge_fields(raw: &mut Fields, before: Option<&Fields>, after: Option<&Fields>) {
    for (key, next) in after.into_iter().flatten() {
        let earlier = before.and_then(|object| object.get(key));
        match raw.get_mut(key) {
            Some(value) => merge(value, earlier, Some(next)),
            None if earlier != Some(next) => {
                let _old = raw.insert(key.clone(), next.clone());
            }
            None => {}
        }
    }
    for (key, earlier) in before.into_iter().flatten() {
        if after.is_some_and(|object| object.contains_key(key)) {
            continue;
        }
        if let Some(value) = raw.get_mut(key) {
            merge(value, Some(earlier), None);
            if value.is_null() || value.as_object().is_some_and(Map::is_empty) {
                let _removed = raw.remove(key);
            }
        }
    }
}

pub(super) fn replace(path: &Path, action: &Action) -> Result<Box<Preferences>, Problem> {
    // Import I/O is outside the writer lock so a slow chooser file does
    // not hold other local saves. It never writes to the selected file.
    let imported = match action {
        Action::Import(source) => Some(legacy::read(source)?),
        Action::Restore => None,
    };
    let _guard = WRITER.lock().map_err(|_write| Problem::Write)?;
    let mut raw = read(path)?;
    drop(typed(&raw)?);
    let fields = raw.as_object_mut().ok_or(Problem::ReadCurrent)?;
    let settings = if let Some(imported) = imported {
        let _earlier = fields.insert(legacy::MIGRATIONS.into(), imported.migrations);
        imported.settings
    } else {
        serde_json::to_value(Preferences::default()).map_err(|_write| Problem::Write)?
    };
    let result =
        serde_json::from_value(settings.clone()).map_err(|_decode| Problem::InvalidImport)?;
    let _earlier = fields.insert(SETTINGS.into(), settings);
    write(path, &raw)?;
    Ok(Box::new(result))
}

fn write(path: &Path, raw: &Value) -> Result<(), Problem> {
    let text = serde_json::to_vec_pretty(raw).map_err(|_write| Problem::Write)?;
    Prefs::write_at(path, &text).map_err(|_write| Problem::Write)
}

#[cfg(test)]
mod tests;
