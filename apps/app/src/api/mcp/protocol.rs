//! JSON-RPC messages of the Model Context Protocol: `initialize`, `ping`,
//! `tools/list` and `tools/call`.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use serde_json::{Value, json};

use super::tools;

const SUPPORTED_VERSIONS: &[&str] = &["2025-06-18", "2025-03-26", "2024-11-05"];
const MAX_SESSIONS: usize = 64;
const UNKNOWN_CLIENT: &str = "An AI assistant";

const INSTRUCTIONS: &str = "You are connected to Plugrinth, a Minecraft launcher. \
You can search Modrinth, look at the user's instances (game profiles), create instances, \
install Modrinth modpacks and add or remove mods, resource packs and shaders. \
Every change opens a dialog in Plugrinth and waits until the user allows it, so tell the \
user to look at the Plugrinth window. To build a modpack: pick a Minecraft version and a \
loader (use get_game_versions), create an instance, search for mods that support that \
version and loader, then install them in one install_projects call.";

/// Client names by session id, so approval dialogs can say who is asking.
static SESSIONS: LazyLock<Mutex<HashMap<String, String>>> =
    LazyLock::new(Default::default);

pub struct Reply {
    pub body: Option<String>,
    pub new_session_id: Option<String>,
}

pub async fn handle_body(body: &[u8], session_id: Option<&str>) -> Reply {
    let message: Value = match serde_json::from_slice(body) {
        Ok(message) => message,
        Err(e) => {
            return Reply {
                body: Some(
                    error(Value::Null, -32700, &format!("Parse error: {e}"))
                        .to_string(),
                ),
                new_session_id: None,
            };
        }
    };

    let client = session_id
        .and_then(|id| SESSIONS.lock().unwrap().get(id).cloned())
        .unwrap_or_else(|| UNKNOWN_CLIENT.to_string());
    let mut new_session_id = None;

    let body = if let Value::Array(messages) = message {
        let mut replies = Vec::new();
        for message in messages {
            if let Some(reply) =
                handle_message(message, &client, &mut new_session_id).await
            {
                replies.push(reply);
            }
        }
        (!replies.is_empty()).then(|| Value::Array(replies).to_string())
    } else {
        handle_message(message, &client, &mut new_session_id)
            .await
            .map(|reply| reply.to_string())
    };

    Reply {
        body,
        new_session_id,
    }
}

async fn handle_message(
    message: Value,
    client: &str,
    new_session_id: &mut Option<String>,
) -> Option<Value> {
    let id = message.get("id").cloned();
    let Some(method) = message.get("method").and_then(Value::as_str) else {
        // A response from the client, or something we don't understand.
        return id.map(|id| error(id, -32600, "Invalid request"));
    };
    // Notifications (no id) never get a reply.
    let id = id?;
    let params = message.get("params").cloned().unwrap_or(Value::Null);

    let result = match method {
        "initialize" => {
            let session = start_session(&params);
            *new_session_id = Some(session);
            Ok(initialize_result(&params))
        }
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tools::definitions() })),
        "tools/call" => {
            let name = params
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let arguments = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            match tools::call(name, arguments, client).await {
                Some(output) => Ok(json!({
                    "content": [{ "type": "text", "text": output.text }],
                    "isError": output.is_error,
                })),
                None => Err((-32602, format!("Unknown tool: {name}"))),
            }
        }
        _ => Err((-32601, format!("Method not found: {method}"))),
    };

    Some(match result {
        Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
        Err((code, message)) => error(id, code, &message),
    })
}

fn start_session(params: &Value) -> String {
    let client = params
        .pointer("/clientInfo/title")
        .or_else(|| params.pointer("/clientInfo/name"))
        .and_then(Value::as_str)
        .filter(|name| !name.trim().is_empty())
        .unwrap_or(UNKNOWN_CLIENT)
        .chars()
        .take(64)
        .collect::<String>();

    let id = uuid::Uuid::new_v4().to_string();
    let mut sessions = SESSIONS.lock().unwrap();
    if sessions.len() >= MAX_SESSIONS {
        sessions.clear();
    }
    sessions.insert(id.clone(), client);
    id
}

fn initialize_result(params: &Value) -> Value {
    let requested = params.get("protocolVersion").and_then(Value::as_str);
    let version = requested
        .filter(|version| SUPPORTED_VERSIONS.contains(version))
        .unwrap_or(SUPPORTED_VERSIONS[0]);
    json!({
        "protocolVersion": version,
        "capabilities": { "tools": { "listChanged": false } },
        "serverInfo": {
            "name": "plugrinth",
            "title": "Plugrinth",
            "version": env!("CARGO_PKG_VERSION"),
        },
        "instructions": INSTRUCTIONS,
    })
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": { "code": code, "message": message },
    })
}
