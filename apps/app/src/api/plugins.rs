//! Tauri commands for the Plugrinth plugin manager (`theseus::plugins`).

use std::path::PathBuf;

use crate::api::Result;
use theseus::plugins::PluginInfo;

pub fn init<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri::plugin::Builder::new("plugin-manager")
        .invoke_handler(tauri::generate_handler![
            plugin_list,
            plugin_folder,
            plugin_set_enabled,
            plugin_read_entry,
            plugin_storage_get,
            plugin_storage_set,
        ])
        .build()
}

/// Lists every plugin folder with its manifest, problems and saved state.
#[tauri::command]
pub async fn plugin_list() -> Result<Vec<PluginInfo>> {
    Ok(theseus::plugins::list_plugins().await?)
}

/// Returns the plugins folder, creating it if needed.
#[tauri::command]
pub async fn plugin_folder() -> Result<PathBuf> {
    Ok(theseus::plugins::get_plugins_dir().await?)
}

/// Turns a plugin on (granting the permissions in its manifest) or off.
#[tauri::command]
pub async fn plugin_set_enabled(id: String, enabled: bool) -> Result<()> {
    Ok(theseus::plugins::set_plugin_enabled(&id, enabled).await?)
}

/// Returns the code of an enabled plugin's entry file.
#[tauri::command]
pub async fn plugin_read_entry(id: String) -> Result<String> {
    Ok(theseus::plugins::read_plugin_entry(&id).await?)
}

/// Reads a value from a plugin's own storage.
#[tauri::command]
pub async fn plugin_storage_get(
    id: String,
    key: String,
) -> Result<Option<serde_json::Value>> {
    Ok(theseus::plugins::storage_get(&id, &key).await?)
}

/// Writes a value to a plugin's own storage; `null` removes the key.
#[tauri::command]
pub async fn plugin_storage_set(
    id: String,
    key: String,
    value: Option<serde_json::Value>,
) -> Result<()> {
    Ok(theseus::plugins::storage_set(&id, &key, value).await?)
}
