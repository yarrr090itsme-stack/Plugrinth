<p align="center">
	<img src="apps/app-frontend/src/assets/plugrinth-icon.svg" alt="Plugrinth logo" width="96" height="96" />
</p>

<h1 align="center">Plugrinth</h1>

<p align="center">
	A Minecraft launcher you can extend with your own plugins.<br />
	Based on the open-source <a href="https://github.com/modrinth/code/tree/main/apps/app">Modrinth App</a>.
</p>

<p align="center">
	<a href="https://github.com/yarrr090itsme-stack/Plugrinth/releases/latest"><b>Download for Windows</b></a> ·
	<a href="PLUGINS.md"><b>Plugin guide</b></a> ·
	<a href="examples/hello-plugin"><b>Example plugin</b></a> ·
	<a href="#build-instances-with-ai-mcp"><b>Build instances with AI</b></a> ·
	<a href="#make-plugins-with-ai"><b>Make plugins with AI</b></a> ·
	<a href="#build-from-source"><b>Build from source</b></a>
</p>

![Plugrinth: browsing modpacks from Modrinth](docs/images/discover.png)

## What is Plugrinth?

Plugrinth is a desktop launcher for Minecraft: Java Edition. It does everything the Modrinth App does, and adds a **plugin system**, so anyone who knows a little JavaScript can add features to the launcher without changing its code.

- **Everything from Modrinth App.** Create instances with Fabric, Forge, Quilt or NeoForge, and install mods, modpacks, resource packs, data packs and shaders straight from [Modrinth](https://modrinth.com).
- **Plugins.** A plugin is a folder with a `plugin.json` and a `main.js`. Drop it into the plugins folder, click **Reload plugins**, and turn it on.
- **Permissions.** A plugin only gets the parts of the API it asks for, and you see the list before you turn it on for the first time.
- **Safe failures.** If a plugin breaks, the launcher keeps working and shows the error on the Plugins page.
- **AI assistants (MCP).** Let Claude Code, Codex or another AI assistant search Modrinth and build instances for you. You approve every change in the launcher.

Plugrinth is a fork of the Modrinth App by Rinth, Inc. It is **not** affiliated with or endorsed by Modrinth.

## Download

**Windows:** get `Plugrinth_x.y.z_x64-setup.exe` from the [latest release](https://github.com/yarrr090itsme-stack/Plugrinth/releases/latest) and run it. It installs for your user only, without administrator rights.

The installer isn't code-signed yet, so Windows SmartScreen may say "Windows protected your PC". Click **More info → Run anyway**. There are no automatic updates yet: download new versions from the [Releases](https://github.com/yarrr090itsme-stack/Plugrinth/releases/latest) page.

macOS and Linux builds aren't published yet. You can [build from source](#build-from-source).

## Plugins

Plugins can:

| Feature                       | API                                                                               |
| ----------------------------- | --------------------------------------------------------------------------------- |
| Add buttons to the sidebar    | `api.ui.addSidebarButton(name, icon, onClick)`                                    |
| Add their own pages           | `api.ui.addPage(route, title, render)`                                            |
| Show notifications            | `api.ui.notify(text)`                                                             |
| React to the game and to mods | `api.events.on("instance:launch" \| "instance:exit" \| "mod:installed", handler)` |
| Save their own data           | `api.storage.get(key)`, `api.storage.set(key, value)`                             |
| Read the list of instances    | `api.instances.list()`                                                            |
| Change how the app looks      | `api.ui.setStyle(css)`, `api.ui.clearStyle()`                                     |

<p>
	<img src="docs/images/plugins-settings.png" alt="The Plugins tab in settings" width="49%" />
	<img src="docs/images/plugin-page.png" alt="A page added by a plugin, with a notification" width="41%" />
</p>

### Themes: Theme Studio

Plugrinth comes with **Theme Studio**, a built-in plugin that changes how the launcher looks. Turn it on in **Settings → Plugins**, then open **Themes** in the sidebar.

- Styles: **Liquid Glass**, **Neon**, **Soft** and **Pixel** (square and blocky, like the Minecraft menus).
- Backgrounds: ready-made gradients, Minecraft-like pixel textures, or **your own picture** from the computer, with **blur** and **darken** sliders.
- Your own **accent color**, **panel color and opacity**, **text color** and **corner rounding**.

Changes show up right away and are saved. Turning the plugin off brings the normal look back.

<p>
	<img src="docs/images/theme-liquid-glass.png" alt="Plugrinth with the Liquid Glass style" width="49%" />
	<img src="docs/images/theme-studio.png" alt="The Theme Studio page with styles, backgrounds and colors" width="49%" />
</p>

### A plugin in 10 lines

`plugins/my-first-plugin/plugin.json`:

```json
{
	"id": "my-first-plugin",
	"name": "My First Plugin",
	"version": "1.0.0",
	"author": "Your name",
	"entry": "main.js",
	"permissions": ["ui.sidebar", "ui.notify"]
}
```

`plugins/my-first-plugin/main.js`:

```js
export default function activate(api) {
	api.ui.addSidebarButton('Say hi', 'star', () => {
		api.ui.notify('Hi from my first plugin!')
	})
}
```

Open **Settings → Plugins → Open plugins folder**, put the folder there, click **Reload plugins** and turn the plugin on. The full guide, with every API function, the permission list and debugging tips, is in **[PLUGINS.md](PLUGINS.md)**.

## Make plugins with AI

You don't have to write the code yourself. AI coding assistants such as [Claude Code](https://claude.com/claude-code) and [OpenAI Codex](https://openai.com/codex/) can write a plugin from a description:

1. Create a folder for your plugin inside the plugins folder and put a copy of [PLUGINS.md](PLUGINS.md) in it.
2. Start Claude Code (`claude`) or Codex (`codex`) in that folder.
3. Describe what you want, for example:

   ```text
   Write a Plugrinth plugin in this folder. Read PLUGINS.md first and use only that API.
   The plugin id is "play-time". Add a sidebar button with the "clock" icon that opens
   a page showing how long I played each instance. Count the time between
   "instance:launch" and "instance:exit", save it with api.storage, and show a
   notification with the session length when I close the game.
   Ask only for the permissions you use.
   ```

4. Click **Reload plugins** in Plugrinth and turn the plugin on. If it shows an error, paste the error back to the assistant.

See [Make a plugin with an AI assistant](PLUGINS.md#make-a-plugin-with-an-ai-assistant-claude-codex) for a longer prompt template and more ideas.

## Build instances with AI (MCP)

Plugrinth has a built-in [MCP](https://modelcontextprotocol.io) server. Connect an AI assistant to it and just say what you want:

```text
Make me a Fabric 1.21.4 instance for good performance with Sodium, Lithium and a minimap.
```

The assistant searches Modrinth, picks versions that fit, and asks Plugrinth to create the instance and install the mods. **Every change opens a dialog in the launcher, and nothing happens until you click Allow.**

<p>
	<img src="docs/images/mcp-approval.png" alt="An AI assistant asking to create an instance" width="45%" />
	<img src="docs/images/mcp-settings.png" alt="The AI assistants tab in settings" width="53%" />
</p>

1. Open **Settings → AI assistants** and turn on **Allow AI assistants to connect**.
2. Copy the command for your assistant from that page. For Claude Code it looks like this:

   ```sh
   claude mcp add --transport http plugrinth http://127.0.0.1:47123/mcp --header "Authorization: Bearer YOUR_TOKEN"
   ```

3. Ask for an instance.

Setup for Codex and other assistants, the list of tools and security notes are in **[docs/MCP.md](docs/MCP.md)**.

## Build from source

To change Plugrinth itself or to run it on macOS or Linux, build it from source. You need [Node.js](https://nodejs.org/), [pnpm](https://pnpm.io/), [Rust](https://www.rust-lang.org/tools/install) and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system.

```bash
git clone https://github.com/yarrr090itsme-stack/Plugrinth.git
cd Plugrinth
pnpm install
cp packages/app-lib/.env.prod packages/app-lib/.env
pnpm app:dev
```

To build the Windows installer yourself, run this in `apps/app`. The installer appears in `target/release/bundle/nsis`:

```bash
pnpm tauri build --bundles nsis
```

The launcher code lives in `apps/app` (Tauri shell), `apps/app-frontend` (Vue UI) and `packages/app-lib` (Rust core). The plugin system is in `packages/app-lib/src/api/plugins.rs`, `apps/app/src/api/plugins.rs` and `apps/app-frontend/src/features/plugins`.

## License

Like the original, the app is licensed under the [GNU GPL v3](apps/app/LICENSE). See [COPYING.md](COPYING.md) for details. Mods, modpacks and other content are downloaded from [Modrinth](https://modrinth.com) through its public API and belong to their authors.

The rest of this file is the original Modrinth monorepo README.

---

![Issues](https://img.shields.io/github/issues-raw/Modrinth/code?color=c78aff&label=issues&style=for-the-badge)
![Pull Requests](https://img.shields.io/github/issues-pr-raw/Modrinth/code?color=c78aff&label=PRs&style=for-the-badge)
![Contributors](https://img.shields.io/github/contributors/Modrinth/code?color=c78aff&label=contributors&style=for-the-badge)
![Lines of Code](https://img.shields.io/endpoint?url=https://loctopus.creeperkatze.dev/github/modrinth/code/badge?style=flat&logoColor=white&color=c78aff&style=for-the-badge)
![Commit Activity](https://img.shields.io/github/commit-activity/m/Modrinth/code?color=c78aff&label=commits&style=for-the-badge)
![Last Commit](https://img.shields.io/github/last-commit/Modrinth/code?color=c78aff&label=last%20commit&style=for-the-badge)

## Modrinth Monorepo

Welcome to the Modrinth Monorepo, the primary codebase for the Modrinth website, app, API and documentation. It contains ![Lines of code](https://img.shields.io/endpoint?url=https://loctopus.creeperkatze.dev/github/modrinth/code/badge%3Fformat%3Dhuman&logoColor=white&color=black&label=) lines of code and has ![Contributors](https://img.shields.io/github/contributors/Modrinth/code?color=black&label=) contributors!

If you're not a developer and you've stumbled upon this repository, you can access the web interface on the [Modrinth website](https://modrinth.com) and download the latest release of the app [here](https://modrinth.com/app).

## Development

This repository contains several projects. For detailed development information, please refer to their respective guides:

| Project       | Directory              | Guide                                                     |
| ------------- | ---------------------- | --------------------------------------------------------- |
| Website       | `apps/frontend`        | [Guide](https://docs.modrinth.com/contributing/knossos/)  |
| App           | `apps/app`             | [Guide](https://docs.modrinth.com/contributing/theseus/)  |
| API           | `apps/labrinth`        | [Guide](https://docs.modrinth.com/contributing/labrinth/) |
| Documentation | `apps/docs`            | [Guide](https://docs.modrinth.com/contributing/docs/)     |

Shared libraries live in `packages/`.

## Contributing

We welcome contributions! Before submitting any contributions, please read our [contributing guidelines](https://docs.modrinth.com/contributing/getting-started/).

If you plan to fork this repository for your own purposes, please review our [copying guidelines](COPYING.md).

## Sponsors

[![CI powered by Namespace](https://namespace.so/oss/badge.svg)](https://namespace.so/github-actions/?utm_source=oss&utm_campaign=modrinth)

Thanks to [Namespace](https://namespace.so/github-actions/?utm_source=oss&utm_campaign=modrinth) for sponsoring Modrinth's CI.

## Security

If you discover a security vulnerability within our codebase, please follow our [responsible disclosure guidelines](https://modrinth.com/legal/security).

## Support

If you need help with the Modrinth web interface or app, please visit our [support page](https://support.modrinth.com). For general inquiries, you can also join our [Discord server](https://discord.modrinth.com).

## License

All packages in this repository are licensed under their respective licenses. See the [copying guidelines](COPYING.md) for details, including restrictions on Modrinth branding.
