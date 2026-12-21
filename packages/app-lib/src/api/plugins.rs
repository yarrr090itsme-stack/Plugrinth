//! Plugrinth plugin manager.
//!
//! Plugins live in the `plugins` folder of the app data directory. Each plugin
//! is one folder that holds a `plugin.json` manifest and a JavaScript entry
//! file. This module finds plugins, validates their manifests, remembers which
//! plugins are enabled and which permissions the user granted them, and keeps
//! a small JSON key-value storage for each plugin.
//!
//! The plugin code itself runs in the frontend; this module only reads files.

use std::collections::{BTreeMap, HashMap};
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::util::io;
use crate::{ErrorKind, State};

/// Folder in the app data directory that holds one folder per plugin.
pub const PLUGINS_FOLDER: &str = "plugins";
/// File in the app data directory that stores enabled plugins and permissions.
const STATE_FILE: &str = "plugins-state.json";
/// Folder in the app data directory that holds the storage of each plugin.
const DATA_FOLDER: &str = "plugin-data";
/// Name of the manifest file inside a plugin folder.
pub const MANIFEST_FILE: &str = "plugin.json";

/// Permissions a plugin can ask for in its manifest.
pub const KNOWN_PERMISSIONS: &[&str] = &[
    "ui.sidebar",
    "ui.pages",
    "ui.notify",
    "events.instance",
    "events.mods",
    "storage",
    "instances.read",
    "ui.theme",
];

/// A plugin that ships with Plugrinth. It is copied into the plugins folder
/// when it is missing there, or when the copy there has a different version.
struct BuiltinPlugin {
    id: &'static str,
    /// File names and contents.
    files: &'static [(&'static str, &'static str)],
}

const BUILTIN_PLUGINS: &[BuiltinPlugin] = &[BuiltinPlugin {
    id: "theme-studio",
    files: &[
        (
            MANIFEST_FILE,
            include_str!("../../../../examples/theme-studio/plugin.json"),
        ),
        (
            "main.js",
            include_str!("../../../../examples/theme-studio/main.js"),
        ),
    ],
}];

const MAX_MANIFEST_BYTES: u64 = 64 * 1024;
const MAX_ENTRY_BYTES: u64 = 5 * 1024 * 1024;
const MAX_STORAGE_BYTES: usize = 1024 * 1024;
const MAX_STORAGE_KEY_CHARS: usize = 256;

/// Serializes changes to the state file and to plugin storage files, so two
/// writes at the same time cannot overwrite each other.
static FILE_LOCK: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));

/// The contents of a plugin's `plugin.json`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    #[serde(default)]
    pub description: String,
    pub entry: String,
    #[serde(default)]
    pub permissions: Vec<String>,
}

/// A plugin folder found in the plugins folder, as shown to the frontend.
#[derive(Serialize, Clone, Debug)]
pub struct PluginInfo {
    /// Name of the plugin's folder.
    pub folder: String,
    /// Full path of the plugin's folder.
    pub path: PathBuf,
    /// The manifest, if `plugin.json` could be read.
    pub manifest: Option<PluginManifest>,
    /// Problems with the plugin. A plugin with errors is never loaded.
    pub errors: Vec<String>,
    /// Whether the user turned the plugin on.
    pub enabled: bool,
    /// Permissions the user approved for this plugin.
    pub granted_permissions: Vec<String>,
    /// Whether the plugin ships with Plugrinth.
    pub builtin: bool,
}

#[derive(Serialize, Deserialize, Default, Debug)]
struct PluginsStateFile {
    #[serde(default)]
    plugins: BTreeMap<String, PluginStateEntry>,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
struct PluginStateEntry {
    #[serde(default)]
    enabled: bool,
    #[serde(default)]
    granted_permissions: Vec<String>,
}

/// Returns the plugins folder, creating it if needed.
pub async fn get_plugins_dir() -> crate::Result<PathBuf> {
    let state = State::get().await?;
    let dir = state.directories.settings_dir.join(PLUGINS_FOLDER);
    io::create_dir_all(&dir).await?;
    Ok(dir)
}

async fn settings_dir() -> crate::Result<PathBuf> {
    Ok(State::get().await?.directories.settings_dir.clone())
}

/// Finds every plugin folder and validates it.
#[tracing::instrument]
pub async fn list_plugins() -> crate::Result<Vec<PluginInfo>> {
    let plugins_dir = get_plugins_dir().await?;
    install_builtin_plugins(&plugins_dir).await;
    let state = read_state(&settings_dir().await?).await;

    let mut plugins = Vec::new();
    let mut entries = io::read_dir(&plugins_dir).await?;
    while let Some(entry) = entries.next_entry().await? {
        let path = entry.path();
        let Some(folder) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if folder.starts_with('.') || !entry.file_type().await?.is_dir() {
            continue;
        }

        let (manifest, errors) = load_manifest(&path, folder).await;
        let saved = manifest
            .as_ref()
            .and_then(|m| state.plugins.get(&m.id))
            .cloned()
            .unwrap_or_default();
        let builtin = BUILTIN_PLUGINS.iter().any(|b| b.id == folder);

        plugins.push(PluginInfo {
            folder: folder.to_string(),
            path,
            manifest,
            errors,
            enabled: saved.enabled,
            granted_permissions: saved.granted_permissions,
            builtin,
        });
    }

    plugins.sort_by_key(|plugin| plugin.folder.to_lowercase());
    Ok(plugins)
}

/// Copies the plugins that ship with Plugrinth into the plugins folder. A
/// plugin that fails to install is logged and skipped, so the other plugins
/// still load.
async fn install_builtin_plugins(plugins_dir: &Path) {
    for plugin in BUILTIN_PLUGINS {
        if let Err(e) = install_builtin_plugin(plugins_dir, plugin).await {
            tracing::warn!(
                "Could not install the built-in plugin {}: {e}",
                plugin.id
            );
        }
    }
}

async fn install_builtin_plugin(
    plugins_dir: &Path,
    plugin: &BuiltinPlugin,
) -> crate::Result<()> {
    let folder = plugins_dir.join(plugin.id);
    let installed = match io::read(folder.join(MANIFEST_FILE)).await {
        Ok(bytes) => serde_json::from_slice::<PluginManifest>(&bytes).ok(),
        Err(_) => None,
    };
    if installed.is_some_and(|m| m.version == builtin_manifest(plugin).version)
    {
        return Ok(());
    }

    io::create_dir_all(&folder).await?;
    for (name, contents) in plugin.files {
        io::write(folder.join(name), contents.as_bytes()).await?;
    }
    Ok(())
}

fn builtin_manifest(plugin: &BuiltinPlugin) -> PluginManifest {
    let (_, json) = plugin
        .files
        .iter()
        .find(|(name, _)| *name == MANIFEST_FILE)
        .expect("every built-in plugin has a manifest");
    serde_json::from_str(json)
        .expect("built-in plugin manifests are valid JSON")
}

/// Turns a plugin on or off. Turning it on grants every permission its
/// manifest asks for, so the frontend must show those permissions to the
/// user first.
#[tracing::instrument]
pub async fn set_plugin_enabled(id: &str, enabled: bool) -> crate::Result<()> {
    let plugin = find_valid_plugin(id).await?;
    let settings_dir = settings_dir().await?;

    let _guard = FILE_LOCK.lock().await;
    let mut state = read_state(&settings_dir).await;
    let entry = state.plugins.entry(id.to_string()).or_default();
    entry.enabled = enabled;
    if enabled {
        entry.granted_permissions = plugin.permissions;
    }
    write_json(&settings_dir.join(STATE_FILE), &state).await
}

/// Reads the entry file of an enabled plugin.
#[tracing::instrument]
pub async fn read_plugin_entry(id: &str) -> crate::Result<String> {
    let manifest = find_valid_plugin(id).await?;
    let state = read_state(&settings_dir().await?).await;
    if !state.plugins.get(id).is_some_and(|s| s.enabled) {
        return Err(ErrorKind::InputError(format!(
            "plugin \"{id}\" is not enabled"
        ))
        .into());
    }

    let folder = get_plugins_dir().await?.join(id);
    let entry_path = resolve_entry(&folder, &manifest.entry)?;
    let bytes = io::read(&entry_path).await?;
    String::from_utf8(bytes).map_err(|_| {
        ErrorKind::InputError(format!(
            "\"{}\" of plugin \"{id}\" is not valid UTF-8 text",
            manifest.entry
        ))
        .into()
    })
}

/// Reads one value from a plugin's storage.
#[tracing::instrument]
pub async fn storage_get(
    id: &str,
    key: &str,
) -> crate::Result<Option<serde_json::Value>> {
    check_storage_access(id, key).await?;
    let _guard = FILE_LOCK.lock().await;
    let data = read_storage(&settings_dir().await?, id).await?;
    Ok(data.get(key).cloned())
}

/// Saves one value in a plugin's storage. `None` (or JSON `null`) removes
/// the key.
#[tracing::instrument(skip(value))]
pub async fn storage_set(
    id: &str,
    key: &str,
    value: Option<serde_json::Value>,
) -> crate::Result<()> {
    check_storage_access(id, key).await?;
    let settings_dir = settings_dir().await?;

    let _guard = FILE_LOCK.lock().await;
    let mut data = read_storage(&settings_dir, id).await?;
    match value {
        None | Some(serde_json::Value::Null) => {
            data.remove(key);
        }
        Some(value) => {
            data.insert(key.to_string(), value);
        }
    }

    let serialized = serde_json::to_vec_pretty(&data)?;
    if serialized.len() > MAX_STORAGE_BYTES {
        return Err(ErrorKind::InputError(format!(
            "storage of plugin \"{id}\" would be larger than {} KB",
            MAX_STORAGE_BYTES / 1024
        ))
        .into());
    }

    let data_dir = settings_dir.join(DATA_FOLDER);
    io::create_dir_all(&data_dir).await?;
    io::write(data_dir.join(format!("{id}.json")), serialized).await?;
    Ok(())
}

async fn check_storage_access(id: &str, key: &str) -> crate::Result<()> {
    if !is_valid_id(id) {
        return Err(ErrorKind::InputError(format!(
            "invalid plugin id \"{id}\""
        ))
        .into());
    }
    if key.is_empty() || key.chars().count() > MAX_STORAGE_KEY_CHARS {
        return Err(ErrorKind::InputError(format!(
            "storage keys must be 1 to {MAX_STORAGE_KEY_CHARS} characters long"
        ))
        .into());
    }

    let state = read_state(&settings_dir().await?).await;
    let allowed = state.plugins.get(id).is_some_and(|s| {
        s.enabled && s.granted_permissions.iter().any(|p| p == "storage")
    });
    if !allowed {
        return Err(ErrorKind::InputError(format!(
            "plugin \"{id}\" is not enabled or does not have the \"storage\" permission"
        ))
        .into());
    }
    Ok(())
}

async fn read_storage(
    settings_dir: &Path,
    id: &str,
) -> crate::Result<HashMap<String, serde_json::Value>> {
    let path = settings_dir.join(DATA_FOLDER).join(format!("{id}.json"));
    match io::read(&path).await {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            Ok(HashMap::new())
        }
        Err(e) => Err(e.into()),
    }
}

/// Reads the state file. A missing or broken file counts as empty, so a bad
/// file can never stop the launcher from starting.
async fn read_state(settings_dir: &Path) -> PluginsStateFile {
    let path = settings_dir.join(STATE_FILE);
    match io::read(&path).await {
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|e| {
            tracing::warn!("Ignoring broken {STATE_FILE}: {e}");
            PluginsStateFile::default()
        }),
        Err(_) => PluginsStateFile::default(),
    }
}

async fn write_json(path: &Path, value: &impl Serialize) -> crate::Result<()> {
    io::write(path, serde_json::to_vec_pretty(value)?).await?;
    Ok(())
}

/// Returns the manifest of a plugin, or an error if it is missing or invalid.
async fn find_valid_plugin(id: &str) -> crate::Result<PluginManifest> {
    if !is_valid_id(id) {
        return Err(ErrorKind::InputError(format!(
            "invalid plugin id \"{id}\""
        ))
        .into());
    }
    let folder = get_plugins_dir().await?.join(id);
    match load_manifest(&folder, id).await {
        (Some(manifest), errors) if errors.is_empty() => Ok(manifest),
        (_, errors) => Err(ErrorKind::InputError(format!(
            "plugin \"{id}\" cannot be loaded: {}",
            errors.join("; ")
        ))
        .into()),
    }
}

/// Reads and validates `plugin.json` in a plugin folder.
async fn load_manifest(
    folder: &Path,
    folder_name: &str,
) -> (Option<PluginManifest>, Vec<String>) {
    let manifest_path = folder.join(MANIFEST_FILE);
    match io::metadata(&manifest_path).await {
        Ok(meta) if meta.len() > MAX_MANIFEST_BYTES => {
            return (
                None,
                vec![format!("{MANIFEST_FILE} is larger than 64 KB")],
            );
        }
        Ok(_) => {}
        Err(_) => {
            return (None, vec![format!("{MANIFEST_FILE} was not found")]);
        }
    }

    let bytes = match io::read(&manifest_path).await {
        Ok(bytes) => bytes,
        Err(e) => {
            return (
                None,
                vec![format!("could not read {MANIFEST_FILE}: {e}")],
            );
        }
    };
    let manifest: PluginManifest = match serde_json::from_slice(&bytes) {
        Ok(manifest) => manifest,
        Err(e) => {
            return (None, vec![format!("{MANIFEST_FILE} is invalid: {e}")]);
        }
    };

    let mut errors = validate_manifest(&manifest, folder_name);
    if errors.is_empty()
        && let Err(e) = resolve_entry(folder, &manifest.entry)
    {
        errors.push(e.to_string());
    }
    (Some(manifest), errors)
}

/// Checks the manifest fields. Does not touch the file system.
fn validate_manifest(
    manifest: &PluginManifest,
    folder_name: &str,
) -> Vec<String> {
    let mut errors = Vec::new();

    if !is_valid_id(&manifest.id) {
        errors.push(
            "\"id\" must be 2 to 64 characters: lowercase letters, digits, '-', '_' or '.', starting with a letter or digit"
                .to_string(),
        );
    } else if manifest.id != folder_name {
        errors.push(format!(
            "\"id\" is \"{}\" but the folder is named \"{folder_name}\"; they must match",
            manifest.id
        ));
    }

    check_text(&mut errors, "name", &manifest.name, 64, true);
    check_text(&mut errors, "version", &manifest.version, 32, true);
    check_text(&mut errors, "author", &manifest.author, 64, true);
    check_text(
        &mut errors,
        "description",
        &manifest.description,
        500,
        false,
    );

    if let Err(e) = check_entry_path(&manifest.entry) {
        errors.push(e);
    }

    let mut seen = Vec::new();
    for permission in &manifest.permissions {
        if !KNOWN_PERMISSIONS.contains(&permission.as_str()) {
            errors.push(format!(
                "unknown permission \"{permission}\"; known permissions: {}",
                KNOWN_PERMISSIONS.join(", ")
            ));
        } else if seen.contains(&permission) {
            errors.push(format!("permission \"{permission}\" is listed twice"));
        }
        seen.push(permission);
    }

    errors
}

fn check_text(
    errors: &mut Vec<String>,
    field: &str,
    value: &str,
    max_chars: usize,
    required: bool,
) {
    if required && value.trim().is_empty() {
        errors.push(format!("\"{field}\" must not be empty"));
    } else if value.chars().count() > max_chars {
        errors.push(format!(
            "\"{field}\" must be at most {max_chars} characters"
        ));
    }
}

/// A plugin id: 2-64 characters, lowercase ASCII letters, digits, `-`, `_`
/// and `.`, starting with a letter or digit. This also makes it a safe folder
/// and file name.
fn is_valid_id(id: &str) -> bool {
    let mut chars = id.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (2..=64).contains(&id.len())
        && (first.is_ascii_lowercase() || first.is_ascii_digit())
        && chars.all(|c| {
            c.is_ascii_lowercase()
                || c.is_ascii_digit()
                || matches!(c, '-' | '_' | '.')
        })
}

/// Checks that `entry` is a relative path to a `.js`/`.mjs` file that stays
/// inside the plugin folder.
fn check_entry_path(entry: &str) -> Result<(), String> {
    let path = Path::new(entry);
    if entry.is_empty() {
        return Err("\"entry\" must not be empty".to_string());
    }
    if entry.contains(['\\', ':']) {
        return Err(
            "\"entry\" must use forward slashes and must not contain ':'"
                .to_string(),
        );
    }
    if !path.components().all(|c| matches!(c, Component::Normal(_))) {
        return Err(
            "\"entry\" must be a relative path inside the plugin folder, without \"..\""
                .to_string(),
        );
    }
    let is_js = path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        e.eq_ignore_ascii_case("js") || e.eq_ignore_ascii_case("mjs")
    });
    if !is_js {
        return Err("\"entry\" must point to a .js or .mjs file".to_string());
    }
    Ok(())
}

/// Returns the full path of the entry file, after checking that it exists,
/// is a normal file of a sane size and (after following links) is still
/// inside the plugin folder.
fn resolve_entry(folder: &Path, entry: &str) -> crate::Result<PathBuf> {
    check_entry_path(entry).map_err(ErrorKind::InputError)?;

    let not_found = || {
        ErrorKind::InputError(format!(
            "entry file \"{entry}\" was not found in the plugin folder"
        ))
    };
    let folder = io::canonicalize(folder).map_err(|_| not_found())?;
    let path = io::canonicalize(folder.join(entry)).map_err(|_| not_found())?;
    if !path.starts_with(&folder) {
        return Err(ErrorKind::InputError(format!(
            "entry file \"{entry}\" is outside the plugin folder"
        ))
        .into());
    }

    let meta = std::fs::metadata(&path).map_err(|_| not_found())?;
    if !meta.is_file() {
        return Err(not_found().into());
    }
    if meta.len() > MAX_ENTRY_BYTES {
        return Err(ErrorKind::InputError(format!(
            "entry file \"{entry}\" is larger than 5 MB"
        ))
        .into());
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest() -> PluginManifest {
        PluginManifest {
            id: "hello-plugin".to_string(),
            name: "Hello".to_string(),
            version: "1.0.0".to_string(),
            author: "Someone".to_string(),
            description: String::new(),
            entry: "main.js".to_string(),
            permissions: vec!["ui.notify".to_string()],
        }
    }

    #[test]
    fn builtin_plugins_are_valid() {
        for plugin in BUILTIN_PLUGINS {
            let errors =
                validate_manifest(&builtin_manifest(plugin), plugin.id);
            assert!(errors.is_empty(), "{}: {errors:?}", plugin.id);
        }
    }

    #[test]
    fn accepts_valid_manifest() {
        assert!(validate_manifest(&manifest(), "hello-plugin").is_empty());
    }

    #[test]
    fn id_must_match_folder() {
        let errors = validate_manifest(&manifest(), "other");
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("must match"));
    }

    #[test]
    fn rejects_bad_ids() {
        for id in ["", "a", "Hello", "-x", "../x", "a/b", "a b", "ä1"] {
            assert!(!is_valid_id(id), "{id} should be invalid");
        }
        for id in ["ab", "hello-plugin", "my.plugin_2", "1x"] {
            assert!(is_valid_id(id), "{id} should be valid");
        }
    }

    #[test]
    fn rejects_unknown_and_duplicate_permissions() {
        let mut m = manifest();
        m.permissions = vec![
            "storage".to_string(),
            "storage".to_string(),
            "fs.write".to_string(),
        ];
        let errors = validate_manifest(&m, "hello-plugin");
        assert_eq!(errors.len(), 2);
    }

    #[test]
    fn rejects_entry_outside_folder() {
        for entry in ["../main.js", "/main.js", "C:\\main.js", "main.ts", ""] {
            assert!(check_entry_path(entry).is_err(), "{entry} should fail");
        }
        assert!(check_entry_path("src/main.mjs").is_ok());
    }

    #[test]
    fn resolves_entry_inside_folder() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("main.js"), "export default () => {}")
            .unwrap();
        assert!(resolve_entry(dir.path(), "main.js").is_ok());
        assert!(resolve_entry(dir.path(), "missing.js").is_err());
    }
}
