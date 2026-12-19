//! Plugrinth's MCP server: lets AI assistants such as Claude Code or Codex
//! search Modrinth and build instances. It only listens on this computer,
//! needs a secret token, and asks the user before every change.

mod approval;
mod config;
mod protocol;
mod server;
mod tools;

use serde::Serialize;
use tauri::AppHandle;

use crate::api::Result;

pub fn init() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri::plugin::Builder::new("mcp")
        .invoke_handler(tauri::generate_handler![
            mcp_get_status,
            mcp_set_enabled,
            mcp_regenerate_token,
            mcp_answer_approval,
        ])
        .build()
}

#[derive(Serialize)]
pub struct McpStatus {
    enabled: bool,
    running: bool,
    port: u16,
    url: String,
    token: String,
    /// Why the server could not start, if it couldn't.
    error: Option<String>,
}

/// Starts or stops the server to match the settings and reports its state.
async fn sync_server(config: &config::McpConfig) -> McpStatus {
    server::set_token(&config.token);
    let error = if config.enabled {
        server::start(config.port)
            .await
            .err()
            .map(|e| format!("{e:#}"))
    } else {
        server::stop();
        None
    };
    McpStatus {
        enabled: config.enabled,
        running: server::running_port().is_some(),
        port: config.port,
        url: format!("http://127.0.0.1:{}/mcp", config.port),
        token: config.token.clone(),
        error,
    }
}

/// Returns the server's state. The app window calls this when it starts,
/// which also starts the server if it is turned on.
#[tauri::command]
pub async fn mcp_get_status(app: AppHandle) -> Result<McpStatus> {
    approval::set_app_handle(app);
    let config = config::load().await?;
    Ok(sync_server(&config).await)
}

#[tauri::command]
pub async fn mcp_set_enabled(
    app: AppHandle,
    enabled: bool,
) -> Result<McpStatus> {
    approval::set_app_handle(app);
    let mut config = config::load().await?;
    config.enabled = enabled;
    config::save(&config).await?;
    Ok(sync_server(&config).await)
}

/// Makes a new token, so clients with the old one can no longer connect.
#[tauri::command]
pub async fn mcp_regenerate_token() -> Result<McpStatus> {
    let mut config = config::load().await?;
    config.token = config::new_token();
    config::save(&config).await?;
    Ok(sync_server(&config).await)
}

/// The user's answer to an approval dialog.
#[tauri::command]
pub async fn mcp_answer_approval(id: String, approved: bool) -> Result<bool> {
    Ok(approval::answer(&id, approved))
}
