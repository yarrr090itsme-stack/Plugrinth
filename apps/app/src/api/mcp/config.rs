//! The MCP server settings, kept in `mcp.json` in the app's settings folder.

use std::path::PathBuf;

use anyhow::Context;
use serde::{Deserialize, Serialize};

const CONFIG_FILE: &str = "mcp.json";
pub const DEFAULT_PORT: u16 = 47123;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct McpConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_port")]
    pub port: u16,
    /// The secret an AI client must send as `Authorization: Bearer <token>`.
    #[serde(default)]
    pub token: String,
}

fn default_port() -> u16 {
    DEFAULT_PORT
}

impl Default for McpConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            port: DEFAULT_PORT,
            token: new_token(),
        }
    }
}

/// A random 64-character secret.
pub fn new_token() -> String {
    format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    )
}

async fn config_path() -> anyhow::Result<PathBuf> {
    let state = theseus::State::get().await?;
    Ok(state.directories.settings_dir.join(CONFIG_FILE))
}

/// Reads the settings, creating them (with a new token) if they don't exist.
pub async fn load() -> anyhow::Result<McpConfig> {
    let path = config_path().await?;
    let mut config = match tokio::fs::read(&path).await {
        Ok(bytes) => serde_json::from_slice::<McpConfig>(&bytes)
            .with_context(|| format!("{} is not valid", path.display()))?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            McpConfig::default()
        }
        Err(e) => {
            return Err(e)
                .with_context(|| format!("could not read {}", path.display()));
        }
    };
    if config.token.len() < 32 {
        config.token = new_token();
        save(&config).await?;
    }
    Ok(config)
}

pub async fn save(config: &McpConfig) -> anyhow::Result<()> {
    let path = config_path().await?;
    let bytes = serde_json::to_vec_pretty(config)?;
    tokio::fs::write(&path, bytes)
        .await
        .with_context(|| format!("could not write {}", path.display()))
}
