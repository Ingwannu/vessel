use std::path::PathBuf;

use serde_json::{Value, json};

const FIXTURE: &str = "vessel-saved-codex-history.json";
const NEXT: &str = "fixture-second-page";

pub(super) fn home() -> PathBuf {
    std::env::var_os("CODEX_HOME").map_or_else(|| PathBuf::from("/fake/codex"), PathBuf::from)
}

pub(super) fn reply(method: &str, request: &Value) -> Option<Value> {
    let file = std::fs::read(home().join(FIXTURE)).ok()?;
    let history: Value = serde_json::from_slice(&file).ok()?;
    let id = history.get("id")?.as_str()?;
    if request.get("threadId")?.as_str()? != id {
        return None;
    }
    let cwd = history.get("cwd")?;
    match method {
        "thread/read" if !request.get("includeTurns")?.as_bool()? => Some(json!({
            "thread": {"id": id, "cwd": cwd, "updatedAt": 7, "historyMode": "paginated",
                "status": {"type": "notLoaded"}, "turns": []}
        })),
        "thread/items/list" if request.get("sortDirection")?.as_str()? == "asc" => {
            match request.get("cursor").and_then(Value::as_str) {
                None => Some(json!({"data": [
                    user("existing", "u1", "plain"), assistant("existing", "a1", "echo: plain"),
                ], "nextCursor": NEXT})),
                Some(NEXT) => Some(json!({"data": [
                    user("outside", "u2", "later question"), assistant("outside", "a2", history.get("reply")?.as_str()?),
                ], "nextCursor": history.get("repeatCursor").and_then(Value::as_bool).filter(|repeat| *repeat).map(|_| NEXT)})),
                Some(_) => None,
            }
        }
        _ => None,
    }
}

fn user(turn: &str, id: &str, text: &str) -> Value {
    json!({"turnId": turn, "item": {"type": "userMessage", "id": id, "content": [{"type": "text", "text": text}]}})
}

fn assistant(turn: &str, id: &str, text: &str) -> Value {
    json!({"turnId": turn, "item": {"type": "agentMessage", "id": id, "text": text}})
}
