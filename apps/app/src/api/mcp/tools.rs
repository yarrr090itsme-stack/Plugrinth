//! The tools AI assistants can call. Tools that change something ask the
//! user first (see `approval`).

use anyhow::{Context, anyhow, bail};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use theseus::data::{InstanceLink, ModLoader};
use theseus::pack::install_from::CreatePackLocation;

use super::approval::{self, Decision};

const MAX_PROJECTS_PER_CALL: usize = 50;
const INSTALL_WAIT: std::time::Duration = std::time::Duration::from_secs(180);
const INSTALL_POLL: std::time::Duration = std::time::Duration::from_secs(2);
const INSTALLABLE_TYPES: &[&str] =
    &["mod", "resourcepack", "shader", "datapack"];
const SEARCHABLE_TYPES: &[&str] = &["mod", "modpack", "resourcepack", "shader"];
const LOADERS: &[&str] = &["vanilla", "fabric", "forge", "quilt", "neoforge"];

pub struct ToolOutput {
    pub text: String,
    pub is_error: bool,
}

/// The tool list sent to clients in `tools/list`.
pub fn definitions() -> Value {
    let read_only = json!({ "readOnlyHint": true, "openWorldHint": true });
    let changes = json!({ "readOnlyHint": false, "destructiveHint": false, "openWorldHint": true });
    json!([
        {
            "name": "search_projects",
            "title": "Search Modrinth",
            "description": "Search Modrinth for mods, modpacks, resource packs or shaders. Filter by Minecraft version and loader to find content that works in an instance.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "Search text, for example \"sodium\" or \"minimap\". Can be empty." },
                    "project_type": { "type": "string", "enum": SEARCHABLE_TYPES, "description": "Kind of project. Default: mod." },
                    "game_version": { "type": "string", "description": "Only projects that support this Minecraft version, for example \"1.21.4\"." },
                    "loader": { "type": "string", "description": "Only projects for this loader, for example \"fabric\", \"forge\", \"neoforge\" or \"quilt\". For shaders: \"iris\" or \"optifine\"." },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 20, "description": "How many results to return. Default: 10." }
                },
                "required": ["query"]
            },
            "annotations": read_only,
        },
        {
            "name": "get_project",
            "title": "Get a Modrinth project",
            "description": "Get details of a Modrinth project by id or slug: description, supported Minecraft versions and loaders, and whether it is needed on the client or the server.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": { "type": "string", "description": "Project id or slug, for example \"sodium\"." }
                },
                "required": ["project"]
            },
            "annotations": read_only,
        },
        {
            "name": "get_game_versions",
            "title": "List Minecraft versions",
            "description": "List the latest Minecraft release versions, newest first.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "limit": { "type": "integer", "minimum": 1, "maximum": 100, "description": "How many versions to return. Default: 20." }
                }
            },
            "annotations": read_only,
        },
        {
            "name": "list_instances",
            "title": "List instances",
            "description": "List the user's instances (game profiles) with their Minecraft version and loader.",
            "inputSchema": { "type": "object", "properties": {} },
            "annotations": { "readOnlyHint": true },
        },
        {
            "name": "list_instance_content",
            "title": "List an instance's content",
            "description": "List the mods, resource packs, shaders and data packs installed in an instance. file_path is what remove_projects needs.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "instance_id": { "type": "string", "description": "The instance id from list_instances." }
                },
                "required": ["instance_id"]
            },
            "annotations": { "readOnlyHint": true },
        },
        {
            "name": "create_instance",
            "title": "Create an instance",
            "description": "Create a new, empty instance. The user must allow it in Plugrinth. Minecraft and the loader are downloaded in the background.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": { "type": "string", "description": "Instance name, up to 64 characters." },
                    "game_version": { "type": "string", "description": "Minecraft version, for example \"1.21.4\"." },
                    "loader": { "type": "string", "enum": LOADERS },
                    "loader_version": { "type": "string", "description": "Loader version. Default: \"stable\". Can also be \"latest\" or an exact version." }
                },
                "required": ["name", "game_version", "loader"]
            },
            "annotations": changes,
        },
        {
            "name": "install_modpack",
            "title": "Install a modpack",
            "description": "Install a Modrinth modpack as a new instance. The user must allow it in Plugrinth.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": { "type": "string", "description": "Modpack project id or slug." },
                    "version_id": { "type": "string", "description": "A specific modpack version id. Default: the newest release." }
                },
                "required": ["project"]
            },
            "annotations": changes,
        },
        {
            "name": "install_projects",
            "title": "Install mods and other content",
            "description": "Install Modrinth projects (mods, resource packs, shaders, data packs) into an instance, with their required dependencies. Plugrinth picks the newest version that fits the instance. Projects that don't support the instance's Minecraft version or loader are skipped. The user must allow it in Plugrinth.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "instance_id": { "type": "string", "description": "The instance id from list_instances or create_instance." },
                    "project_ids": {
                        "type": "array",
                        "items": { "type": "string" },
                        "minItems": 1,
                        "maxItems": MAX_PROJECTS_PER_CALL,
                        "description": "Project ids or slugs, for example [\"sodium\", \"lithium\"]."
                    }
                },
                "required": ["instance_id", "project_ids"]
            },
            "annotations": changes,
        },
        {
            "name": "remove_projects",
            "title": "Remove content",
            "description": "Remove mods or other content from an instance. Use file_path values from list_instance_content. The user must allow it in Plugrinth.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "instance_id": { "type": "string" },
                    "file_paths": {
                        "type": "array",
                        "items": { "type": "string" },
                        "minItems": 1,
                        "maxItems": MAX_PROJECTS_PER_CALL
                    }
                },
                "required": ["instance_id", "file_paths"]
            },
            "annotations": { "readOnlyHint": false, "destructiveHint": true },
        }
    ])
}

/// Runs a tool. Returns `None` for an unknown tool name.
pub async fn call(
    name: &str,
    arguments: Value,
    client: &str,
) -> Option<ToolOutput> {
    let result = match name {
        "search_projects" => search_projects(parse(arguments)).await,
        "get_project" => get_project(parse(arguments)).await,
        "get_game_versions" => get_game_versions(parse(arguments)).await,
        "list_instances" => list_instances().await,
        "list_instance_content" => {
            list_instance_content(parse(arguments)).await
        }
        "create_instance" => create_instance(parse(arguments), client).await,
        "install_modpack" => install_modpack(parse(arguments), client).await,
        "install_projects" => install_projects(parse(arguments), client).await,
        "remove_projects" => remove_projects(parse(arguments), client).await,
        _ => return None,
    };
    Some(match result {
        Ok(text) => ToolOutput {
            text,
            is_error: false,
        },
        Err(e) => ToolOutput {
            text: format!("Error: {e:#}"),
            is_error: true,
        },
    })
}

fn parse<T: DeserializeOwned>(arguments: Value) -> anyhow::Result<T> {
    serde_json::from_value(arguments)
        .map_err(|e| anyhow!("invalid arguments: {e}"))
}

fn pretty(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_default()
}

/// The string form of a value that serializes to a JSON string.
fn as_text<T: serde::Serialize>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(Value::String(text)) => text,
        Ok(other) => other.to_string(),
        Err(_) => String::new(),
    }
}

async fn require_approval(
    client: &str,
    title: String,
    items: Vec<String>,
) -> anyhow::Result<()> {
    match approval::ask(client, title, items).await {
        Decision::Approved => Ok(()),
        Decision::Denied => bail!(
            "the user declined this in Plugrinth. Don't retry it unless the user asks."
        ),
        Decision::TimedOut => {
            bail!("the user did not answer in Plugrinth within 5 minutes")
        }
        Decision::Unavailable(reason) => {
            bail!("could not ask the user: {reason}")
        }
    }
}

#[derive(Deserialize)]
struct SearchArgs {
    #[serde(default)]
    query: String,
    project_type: Option<String>,
    game_version: Option<String>,
    loader: Option<String>,
    limit: Option<u32>,
}

async fn search_projects(
    args: anyhow::Result<SearchArgs>,
) -> anyhow::Result<String> {
    let args = args?;
    let project_type = args.project_type.as_deref().unwrap_or("mod");
    if !SEARCHABLE_TYPES.contains(&project_type) {
        bail!(
            "project_type must be one of: {}",
            SEARCHABLE_TYPES.join(", ")
        );
    }

    let mut facets = vec![vec![format!("project_type:{project_type}")]];
    if let Some(version) = args.game_version.filter(|v| !v.trim().is_empty()) {
        facets.push(vec![format!("versions:{}", version.trim())]);
    }
    if let Some(loader) = args.loader.filter(|l| !l.trim().is_empty()) {
        facets
            .push(vec![format!("categories:{}", loader.trim().to_lowercase())]);
    }
    let limit = args.limit.unwrap_or(10).clamp(1, 20);

    let query = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("query", args.query.trim())
        .append_pair("facets", &serde_json::to_string(&facets)?)
        .append_pair("limit", &limit.to_string())
        .finish();
    let results =
        theseus::cache::get_search_results(&format!("?{query}"), None)
            .await?
            .context("Modrinth returned no search results")?;

    let hits: Vec<Value> = results
        .result
        .hits
        .iter()
        .map(|hit| {
            let recent_versions: Vec<&String> =
                hit.versions.iter().rev().take(8).collect();
            json!({
                "project_id": hit.project_id,
                "slug": hit.slug,
                "title": hit.title,
                "description": hit.description,
                "project_type": hit.project_type,
                "author": hit.author,
                "downloads": hit.downloads,
                "categories": hit.display_categories,
                "recent_game_versions": recent_versions,
                "client_side": hit.client_side,
                "server_side": hit.server_side,
            })
        })
        .collect();
    Ok(pretty(
        &json!({ "total_hits": results.result.total_hits, "hits": hits }),
    ))
}

#[derive(Deserialize)]
struct ProjectArgs {
    project: String,
}

async fn fetch_project(id: &str) -> anyhow::Result<theseus::data::Project> {
    let id = id.trim();
    if id.is_empty() {
        bail!("project must not be empty");
    }
    theseus::cache::get_project(id, None)
        .await?
        .with_context(|| format!("project \"{id}\" was not found on Modrinth"))
}

async fn get_project(
    args: anyhow::Result<ProjectArgs>,
) -> anyhow::Result<String> {
    let project = fetch_project(&args?.project).await?;
    let slug = project.slug.clone().unwrap_or_else(|| project.id.clone());
    Ok(pretty(&json!({
        "project_id": project.id,
        "slug": project.slug,
        "title": project.title,
        "description": project.description,
        "project_type": project.project_type,
        "loaders": project.loaders,
        "game_versions": project.game_versions,
        "client_side": project.client_side,
        "server_side": project.server_side,
        "downloads": project.downloads,
        "categories": project.categories,
        "url": format!("https://modrinth.com/{}/{slug}", project.project_type),
    })))
}

#[derive(Deserialize)]
struct GameVersionArgs {
    limit: Option<usize>,
}

async fn get_game_versions(
    args: anyhow::Result<GameVersionArgs>,
) -> anyhow::Result<String> {
    let limit = args?.limit.unwrap_or(20).clamp(1, 100);
    let manifest = theseus::metadata::get_minecraft_versions().await?;
    let releases: Vec<String> = manifest
        .versions
        .iter()
        .filter(|version| as_text(&version.ty) == "release")
        .take(limit)
        .map(|version| as_text(&version.id))
        .collect();
    Ok(pretty(&json!({
        "latest_release": as_text(&manifest.latest.release),
        "releases": releases,
    })))
}

async fn list_instances() -> anyhow::Result<String> {
    let instances = theseus::instance::list().await?;
    let list: Vec<Value> = instances
        .iter()
        .map(|metadata| {
            json!({
                "instance_id": metadata.instance.id,
                "name": metadata.instance.name,
                "game_version": metadata.applied_content_set.game_version,
                "loader": metadata.applied_content_set.loader,
                "loader_version": metadata.applied_content_set.loader_version,
                "install_stage": metadata.instance.install_stage,
                "content_locked": metadata.content_locked,
            })
        })
        .collect();
    Ok(pretty(&json!({ "instances": list })))
}

async fn fetch_instance(
    id: &str,
) -> anyhow::Result<theseus::data::InstanceMetadata> {
    theseus::instance::get(id.trim()).await?.with_context(|| {
        format!("no instance with id \"{id}\"; use list_instances")
    })
}

/// Like [`fetch_instance`], but first waits for a running Minecraft or modpack
/// install to finish, because content can't be changed until then.
async fn fetch_ready_instance(
    id: &str,
) -> anyhow::Result<theseus::data::InstanceMetadata> {
    let deadline = tokio::time::Instant::now() + INSTALL_WAIT;
    loop {
        let instance = fetch_instance(id).await?;
        let stage = instance.instance.install_stage.as_str();
        if !matches!(stage, "minecraft_installing" | "pack_installing") {
            return Ok(instance);
        }
        if tokio::time::Instant::now() >= deadline {
            bail!("this instance is still installing; try again in a minute");
        }
        tokio::time::sleep(INSTALL_POLL).await;
    }
}

#[derive(Deserialize)]
struct InstanceArgs {
    instance_id: String,
}

async fn list_instance_content(
    args: anyhow::Result<InstanceArgs>,
) -> anyhow::Result<String> {
    let instance = fetch_instance(&args?.instance_id).await?;
    let items =
        theseus::instance::get_content_items(&instance.instance.id, None)
            .await?;
    let list: Vec<Value> = items
        .iter()
        .map(|item| {
            json!({
                "file_path": item.file_path,
                "title": item.project.as_ref().map(|p| p.title.as_str()).unwrap_or(item.file_name.as_str()),
                "project_id": item.project.as_ref().map(|p| p.id.as_str()),
                "version": item.version.as_ref().map(|v| v.version_number.as_str()),
                "project_type": item.project_type,
                "enabled": item.enabled,
            })
        })
        .collect();
    Ok(pretty(&json!({
        "instance": instance.instance.name,
        "game_version": instance.applied_content_set.game_version,
        "loader": instance.applied_content_set.loader,
        "content": list,
    })))
}

fn loader_name(loader: &str) -> &str {
    match loader {
        "vanilla" => "Vanilla",
        "fabric" => "Fabric",
        "forge" => "Forge",
        "quilt" => "Quilt",
        "neoforge" => "NeoForge",
        other => other,
    }
}

#[derive(Deserialize)]
struct CreateArgs {
    name: String,
    game_version: String,
    loader: String,
    loader_version: Option<String>,
}

async fn create_instance(
    args: anyhow::Result<CreateArgs>,
    client: &str,
) -> anyhow::Result<String> {
    let args = args?;
    let name = args.name.trim().to_string();
    if name.is_empty() || name.chars().count() > 64 {
        bail!("name must be 1 to 64 characters");
    }
    let loader_key = args.loader.trim().to_lowercase();
    if !LOADERS.contains(&loader_key.as_str()) {
        bail!("loader must be one of: {}", LOADERS.join(", "));
    }
    let loader: ModLoader = serde_json::from_value(json!(loader_key))?;

    let game_version = args.game_version.trim().to_string();
    let manifest = theseus::metadata::get_minecraft_versions().await?;
    if !manifest
        .versions
        .iter()
        .any(|v| as_text(&v.id) == game_version)
    {
        bail!(
            "Minecraft version \"{game_version}\" does not exist; use get_game_versions"
        );
    }

    let loader_version = (loader_key != "vanilla").then(|| {
        args.loader_version
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| "stable".to_string())
    });

    let loader_line = match &loader_version {
        Some(version) => {
            format!("Loader: {} ({version})", loader_name(&loader_key))
        }
        None => "Loader: none (vanilla)".to_string(),
    };
    require_approval(
        client,
        "Create a new instance".to_string(),
        vec![
            format!("Name: {name}"),
            format!("Minecraft {game_version}"),
            loader_line,
        ],
    )
    .await?;

    let job = theseus::install::create_instance(
        name,
        game_version,
        loader,
        loader_version,
        None,
        None,
        InstanceLink::Unmanaged,
    )
    .await?;
    Ok(pretty(&json!({
        "instance_id": job.instance_id,
        "status": job.status,
        "note": "The instance was created. Minecraft and the loader are downloading in the background. You can call install_projects now: it waits until the download is done.",
    })))
}

#[derive(Deserialize)]
struct ModpackArgs {
    project: String,
    version_id: Option<String>,
}

async fn install_modpack(
    args: anyhow::Result<ModpackArgs>,
    client: &str,
) -> anyhow::Result<String> {
    let args = args?;
    let project = fetch_project(&args.project).await?;
    if project.project_type != "modpack" {
        bail!(
            "\"{}\" is a {}, not a modpack; use install_projects for it",
            project.title,
            project.project_type
        );
    }

    let version = match args.version_id.filter(|v| !v.trim().is_empty()) {
        Some(version_id) => {
            let version = theseus::cache::get_version(version_id.trim(), None)
                .await?
                .with_context(|| {
                    format!("version \"{version_id}\" was not found")
                })?;
            if version.project_id != project.id {
                bail!("version \"{version_id}\" belongs to another project");
            }
            version
        }
        None => {
            let mut versions =
                theseus::cache::get_project_versions(&project.id, None)
                    .await?
                    .unwrap_or_default();
            versions.sort_by_key(|v| std::cmp::Reverse(v.date_published));
            let newest_release =
                versions.iter().position(|v| v.version_type == "release");
            match newest_release {
                Some(index) => versions.swap_remove(index),
                None => versions
                    .into_iter()
                    .next()
                    .context("this modpack has no versions")?,
            }
        }
    };

    require_approval(
        client,
        "Install a modpack as a new instance".to_string(),
        vec![
            format!("{} {}", project.title, version.version_number),
            format!(
                "Minecraft {}, {}",
                version.game_versions.join(", "),
                version
                    .loaders
                    .iter()
                    .map(|l| loader_name(l))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        ],
    )
    .await?;

    let job = theseus::install::create_modpack_instance(
        CreatePackLocation::FromVersionId {
            project_id: project.id.clone(),
            version_id: version.id.clone(),
            title: project.title.clone(),
            icon_url: project.icon_url.clone(),
        },
        None,
    )
    .await?;
    Ok(pretty(&json!({
        "instance_id": job.instance_id,
        "status": job.status,
        "note": "The modpack is installing in the background. Check list_instances for its install_stage.",
    })))
}

#[derive(Deserialize)]
struct InstallArgs {
    instance_id: String,
    project_ids: Vec<String>,
}

async fn install_projects(
    args: anyhow::Result<InstallArgs>,
    client: &str,
) -> anyhow::Result<String> {
    let args = args?;
    if args.project_ids.is_empty()
        || args.project_ids.len() > MAX_PROJECTS_PER_CALL
    {
        bail!("project_ids must have 1 to {MAX_PROJECTS_PER_CALL} entries");
    }
    let instance = fetch_ready_instance(&args.instance_id).await?;
    if instance.content_locked {
        bail!(
            "this instance's content is locked (it belongs to a modpack or a shared instance)"
        );
    }
    let game_version = instance.applied_content_set.game_version.clone();
    let loader = as_text(&instance.applied_content_set.loader);

    let mut accepted = Vec::new();
    let mut skipped = Vec::new();
    for id in &args.project_ids {
        let project = match fetch_project(id).await {
            Ok(project) => project,
            Err(e) => {
                skipped.push(json!({ "project": id, "reason": e.to_string() }));
                continue;
            }
        };
        let reason =
            if !INSTALLABLE_TYPES.contains(&project.project_type.as_str()) {
                Some(format!(
                    "{}s can't be installed into an instance",
                    project.project_type
                ))
            } else if !project.game_versions.contains(&game_version) {
                Some(format!("does not support Minecraft {game_version}"))
            } else if project.project_type == "mod"
                && !project.loaders.contains(&loader)
            {
                Some(format!("does not support {}", loader_name(&loader)))
            } else if accepted
                .iter()
                .any(|p: &theseus::data::Project| p.id == project.id)
            {
                Some("listed twice".to_string())
            } else {
                None
            };
        match reason {
            Some(reason) => {
                skipped.push(
                    json!({ "project": project.title, "reason": reason }),
                );
            }
            None => accepted.push(project),
        }
    }
    if accepted.is_empty() {
        bail!(
            "none of the projects can be installed: {}",
            Value::Array(skipped)
        );
    }

    let mut items: Vec<String> = accepted
        .iter()
        .map(|project| format!("{} ({})", project.title, project.project_type))
        .collect();
    items.push("Required dependencies are installed too.".to_string());
    require_approval(
        client,
        format!(
            "Install {} project(s) into \"{}\"",
            accepted.len(),
            instance.instance.name
        ),
        items,
    )
    .await?;

    let mut installed = Vec::new();
    for project in &accepted {
        let request = serde_json::from_value(json!({
            "project_id": project.id,
            "version_id": null,
            "content_type": project.project_type,
        }))?;
        match theseus::instance::install_project_with_dependencies(
            &instance.instance.id,
            request,
        )
        .await
        {
            Ok(plan) => installed.push(json!({
                "project": project.title,
                "version_id": plan.primary.version_id,
                "dependencies": plan.dependencies.len(),
            })),
            Err(e) => skipped.push(
                json!({ "project": project.title, "reason": e.to_string() }),
            ),
        }
    }
    if installed.is_empty() {
        bail!("nothing was installed: {}", Value::Array(skipped));
    }
    Ok(pretty(&json!({
        "installing": installed,
        "skipped": skipped,
        "note": "Files download in the background. Use list_instance_content to check.",
    })))
}

#[derive(Deserialize)]
struct RemoveArgs {
    instance_id: String,
    file_paths: Vec<String>,
}

async fn remove_projects(
    args: anyhow::Result<RemoveArgs>,
    client: &str,
) -> anyhow::Result<String> {
    let args = args?;
    if args.file_paths.is_empty()
        || args.file_paths.len() > MAX_PROJECTS_PER_CALL
    {
        bail!("file_paths must have 1 to {MAX_PROJECTS_PER_CALL} entries");
    }
    let instance = fetch_ready_instance(&args.instance_id).await?;
    let items =
        theseus::instance::get_content_items(&instance.instance.id, None)
            .await?;

    let mut targets = Vec::new();
    for path in &args.file_paths {
        let item = items
            .iter()
            .find(|item| &item.file_path == path)
            .with_context(|| format!("\"{path}\" is not in this instance; use list_instance_content"))?;
        if !targets.iter().any(|(p, _): &(String, String)| p == path) {
            let title = item
                .project
                .as_ref()
                .map(|p| p.title.clone())
                .unwrap_or_else(|| item.file_name.clone());
            targets.push((path.clone(), title));
        }
    }

    require_approval(
        client,
        format!(
            "Remove {} file(s) from \"{}\"",
            targets.len(),
            instance.instance.name
        ),
        targets.iter().map(|(_, title)| title.clone()).collect(),
    )
    .await?;

    let mut removed = Vec::new();
    let mut failed = Vec::new();
    for (path, title) in targets {
        match theseus::instance::remove_project(&instance.instance.id, &path)
            .await
        {
            Ok(()) => removed.push(title),
            Err(e) => {
                failed.push(json!({ "file": title, "reason": e.to_string() }))
            }
        }
    }
    Ok(pretty(&json!({ "removed": removed, "failed": failed })))
}
