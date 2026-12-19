//! Asks the user in the app before an AI assistant changes anything.
//!
//! The server sends an `mcp-approval-request` event to the app window and
//! waits until the user answers with the `mcp_answer_approval` command.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, OnceLock};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tokio::sync::oneshot;

const REQUEST_EVENT: &str = "mcp-approval-request";
const CLOSED_EVENT: &str = "mcp-approval-closed";
const APPROVAL_TIMEOUT: Duration = Duration::from_secs(5 * 60);
const MAX_PENDING: usize = 5;

static APP: OnceLock<AppHandle> = OnceLock::new();
static PENDING: LazyLock<Mutex<HashMap<String, oneshot::Sender<bool>>>> =
    LazyLock::new(Default::default);

#[derive(Clone, Debug, Serialize)]
pub struct ApprovalRequest {
    pub id: String,
    /// The name the AI client gave itself, for example "claude-code".
    pub client: String,
    pub title: String,
    pub items: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
struct ApprovalClosed {
    id: String,
}

pub enum Decision {
    Approved,
    Denied,
    TimedOut,
    Unavailable(&'static str),
}

pub fn set_app_handle(app: AppHandle) {
    let _ = APP.set(app);
}

/// Shows an approval dialog in the app and waits for the user's answer.
pub async fn ask(client: &str, title: String, items: Vec<String>) -> Decision {
    let Some(app) = APP.get() else {
        return Decision::Unavailable("the Plugrinth window is not open");
    };

    let id = uuid::Uuid::new_v4().to_string();
    let (tx, rx) = oneshot::channel();
    {
        let mut pending = PENDING.lock().unwrap();
        if pending.len() >= MAX_PENDING {
            return Decision::Unavailable(
                "too many requests are already waiting for the user",
            );
        }
        pending.insert(id.clone(), tx);
    }

    let request = ApprovalRequest {
        id: id.clone(),
        client: client.chars().take(64).collect(),
        title,
        items,
    };
    if app.emit(REQUEST_EVENT, &request).is_err() {
        PENDING.lock().unwrap().remove(&id);
        return Decision::Unavailable("the Plugrinth window is not open");
    }

    let answer = tokio::time::timeout(APPROVAL_TIMEOUT, rx).await;
    PENDING.lock().unwrap().remove(&id);
    match answer {
        Ok(Ok(true)) => Decision::Approved,
        Ok(_) => Decision::Denied,
        Err(_) => {
            let _ = app.emit(CLOSED_EVENT, &ApprovalClosed { id });
            Decision::TimedOut
        }
    }
}

/// Passes the user's answer to the waiting request. Returns false if the
/// request is no longer waiting (for example, it timed out).
pub fn answer(id: &str, approved: bool) -> bool {
    let sender = PENDING.lock().unwrap().remove(id);
    sender.is_some_and(|tx| tx.send(approved).is_ok())
}

/// Denies every waiting request, for example when the server is turned off.
pub fn deny_all() {
    let pending: Vec<_> = PENDING.lock().unwrap().drain().collect();
    for (id, tx) in pending {
        let _ = tx.send(false);
        if let Some(app) = APP.get() {
            let _ = app.emit(CLOSED_EVENT, &ApprovalClosed { id });
        }
    }
}
