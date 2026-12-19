# Build instances with AI (MCP)

Plugrinth can run a small [MCP](https://modelcontextprotocol.io) server. AI assistants such as
**Claude Code** or **Codex** connect to it and can then search Modrinth, create instances and
install mods for you. You just describe what you want:

> Make me a Fabric 1.21.4 instance for good performance with Sodium, Lithium and a minimap.

**Nothing changes without you.** Every change (a new instance, a mod to install or remove) opens a
dialog in Plugrinth that shows exactly what the assistant wants to do. Click **Allow** or **Deny**.

![The approval dialog](images/mcp-approval.png)

## Turn it on

1. Open **Settings → AI assistants**.
2. Turn on **Allow AI assistants to connect**.
3. Copy the ready-made command or config for your assistant from that page. It already contains
   your address and token.

![The AI assistants settings tab](images/mcp-settings.png)

Keep Plugrinth open while the assistant works: the server runs inside the app.

## Connect Claude Code

Run this once in a terminal (the settings page shows it with your real token):

```sh
claude mcp add --transport http plugrinth http://127.0.0.1:47123/mcp --header "Authorization: Bearer YOUR_TOKEN"
```

Then start `claude` and ask for an instance. Check the connection with `/mcp` inside Claude Code.

## Connect Codex

Add this to `~/.codex/config.toml` (the settings page shows it with your real token):

```toml
[mcp_servers.plugrinth]
url = "http://127.0.0.1:47123/mcp"
http_headers = { "Authorization" = "Bearer YOUR_TOKEN" }
# Gives you time to answer the approval dialog in Plugrinth.
tool_timeout_sec = 300
```

If you'd rather not keep the token in the file, put it in an environment variable and use
`bearer_token_env_var = "PLUGRINTH_TOKEN"` instead of `http_headers`.

## Other assistants

Any client that supports **Streamable HTTP** MCP servers works. Use `http://127.0.0.1:47123/mcp`
as the URL and send the header `Authorization: Bearer YOUR_TOKEN`.

## What the assistant can do

| Tool                    | What it does                                                        | Asks you first |
| ----------------------- | ------------------------------------------------------------------- | -------------- |
| `search_projects`       | Search Modrinth for mods, modpacks, resource packs or shaders       | No             |
| `get_project`           | Read one project: description, game versions, loaders               | No             |
| `get_game_versions`     | List Minecraft releases                                             | No             |
| `list_instances`        | List your instances                                                 | No             |
| `list_instance_content` | List the mods and packs in one instance                             | No             |
| `create_instance`       | Create an instance (vanilla, Fabric, Forge, Quilt or NeoForge)      | **Yes**        |
| `install_modpack`       | Install a Modrinth modpack as a new instance                        | **Yes**        |
| `install_projects`      | Install mods, resource packs or shaders (and required dependencies) | **Yes**        |
| `remove_projects`       | Remove files from an instance                                       | **Yes**        |

The assistant can't launch the game, open other files on your computer, or touch your Minecraft account.
Projects that don't fit the instance (wrong game version or loader) are skipped and the assistant
is told why.

## Example prompts

- "Make me a Fabric 1.21.4 instance for good performance. Add Sodium, Lithium and a minimap."
- "Find a cozy farming modpack for 1.20.1 and install it."
- "What mods are in my _Survival_ instance? Remove the ones that are only for debugging."
- "Add a nice shader and a faithful-style resource pack to my newest instance."

## Security

- The server is **off** by default and only listens on `127.0.0.1`, so other computers can't
  reach it.
- Every request needs the token. Treat it like a password. If it leaks, click **New token** in
  the settings and update your assistant.
- Requests from web pages (other than `localhost`) are rejected, so a website you visit can't
  use the server.
- If you don't answer an approval dialog within 5 minutes, the change is cancelled.
- Turning the server off cancels every waiting request.

## Troubleshooting

| Problem                                 | Fix                                                                                     |
| --------------------------------------- | --------------------------------------------------------------------------------------- |
| The assistant can't connect             | Check that Plugrinth is open and **Allow AI assistants to connect** is on.              |
| `401 Unauthorized`                      | The token is wrong or was replaced. Copy the command or config again from the settings. |
| "Could not start" in the settings       | Another program uses port 47123. Close it, then turn the setting off and on again.      |
| Codex gives up while the dialog is open | Raise `tool_timeout_sec` in `config.toml`.                                              |
