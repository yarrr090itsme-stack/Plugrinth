# Writing Plugrinth plugins

A Plugrinth plugin is a small JavaScript file plus a `plugin.json` that describes it. Plugins can add buttons to the sidebar, add their own pages, show notifications, react to the game starting or stopping, save their own data and read the list of instances.

You don't need to build Plugrinth to write a plugin. A text editor and the app are enough.

- [Quick start: your first plugin in 5 minutes](#quick-start-your-first-plugin-in-5-minutes)
- [Plugin folder](#plugin-folder)
- [plugin.json](#pluginjson)
- [main.js](#mainjs)
- [Permissions](#permissions)
- [API reference](#api-reference)
- [Icons](#icons)
- [Debugging](#debugging)
- [Make a plugin with an AI assistant (Claude, Codex)](#make-a-plugin-with-an-ai-assistant-claude-codex)
- [Security](#security)

![The Plugins tab in Plugrinth settings](docs/images/plugins-settings.png)

## Quick start: your first plugin in 5 minutes

1. Open Plugrinth, go to **Settings → Plugins** and click **Open plugins folder**.
2. In that folder, create a folder called `my-first-plugin`.
3. Inside it, create `plugin.json`:

   ```json
   {
   	"id": "my-first-plugin",
   	"name": "My First Plugin",
   	"version": "1.0.0",
   	"author": "Your name",
   	"description": "Says hello.",
   	"entry": "main.js",
   	"permissions": ["ui.sidebar", "ui.notify"]
   }
   ```

4. Next to it, create `main.js`:

   ```js
   export default function activate(api) {
   	api.ui.addSidebarButton('Say hi', 'star', () => {
   		api.ui.notify('Hi from my first plugin!')
   	})
   }
   ```

5. Back in **Settings → Plugins**, click **Reload plugins**. Your plugin shows up as **Off**.
6. Turn it on. Plugrinth shows the permissions the plugin asks for. Click **Allow and turn on**.
7. A star button appears in the left sidebar. Click it and you get a notification.

That's a whole plugin. For a bigger example (its own page, storage, instances, game events), see [`examples/hello-plugin`](examples/hello-plugin). You can copy that folder into your plugins folder to try it.

![The page added by the example plugin](docs/images/plugin-page.png)

## Plugin folder

Plugins live in the `plugins` folder inside Plugrinth's data folder:

| System  | Folder                                            |
| ------- | ------------------------------------------------- |
| Windows | `%APPDATA%\Plugrinth\plugins`                     |
| macOS   | `~/Library/Application Support/Plugrinth/plugins` |
| Linux   | `~/.local/share/Plugrinth/plugins`                |

The **Open plugins folder** button opens it for you. One plugin is one folder:

```
plugins/
└── my-first-plugin/        <- the folder name must equal the "id" in plugin.json
    ├── plugin.json
    └── main.js
```

Plugrinth reads this folder when it starts and when you click **Reload plugins**. After you change a plugin's files, click **Reload plugins** to load the new version.

Plugins marked **Built-in** ship with Plugrinth. Plugrinth puts them back in the folder if they are missing and replaces them when a Plugrinth update brings a new version. To stop using one, turn it off.

## plugin.json

| Field         | Required | What it is                                                                                                                |
| ------------- | -------- | ------------------------------------------------------------------------------------------------------------------------- |
| `id`          | yes      | 2–64 characters: lowercase letters, digits, `-`, `_` or `.`, starting with a letter or digit. Must equal the folder name. |
| `name`        | yes      | The name shown to users, up to 64 characters.                                                                             |
| `version`     | yes      | Your plugin's version, for example `1.0.0`. Up to 32 characters.                                                          |
| `author`      | yes      | Who made it, up to 64 characters.                                                                                         |
| `description` | no       | One or two sentences about what it does, up to 500 characters.                                                            |
| `entry`       | yes      | The JavaScript file to run, relative to the plugin folder, for example `main.js`. Must end in `.js` or `.mjs`.            |
| `permissions` | no       | The list of [permissions](#permissions) the plugin needs. Without a permission, the matching API throws an error.         |

If `plugin.json` is broken, the plugin shows as **Invalid** on the Plugins page together with the reason, and the other plugins keep working.

## main.js

`main.js` is an [ES module](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Modules). Plugrinth calls its default export once, when the plugin is turned on, and passes it the `api` object:

```js
export default function activate(api) {
	// Set up your buttons, pages and event handlers here.
}

// Optional: runs when the plugin is turned off or reloaded.
export function deactivate() {
	// Stop timers, close connections, etc.
}
```

Good to know:

- `activate` can be `async`.
- Instead of exporting `deactivate`, `activate` can return a cleanup function.
- Everything a plugin adds through the API (buttons, pages, event handlers) is removed automatically when the plugin is turned off. You only need `deactivate` for things you started yourself, like `setInterval`.
- A plugin is a single file: `import` of other files from the plugin folder is not supported. If your code grows, bundle it into one file with a tool like [esbuild](https://esbuild.github.io/).
- Plugins can use normal browser features: `document`, `fetch`, `setTimeout`, `localStorage` and so on. Prefer `api.storage` over `localStorage`, because `api.storage` is kept per plugin.

## Permissions

A plugin gets only the parts of the API that it lists in `permissions`. Before a plugin is turned on for the first time (and again if it asks for new permissions after an update), Plugrinth shows the user what it asks for.

| Permission        | Gives access to                              | Shown to the user as                                     |
| ----------------- | -------------------------------------------- | -------------------------------------------------------- |
| `ui.sidebar`      | `api.ui.addSidebarButton`                    | Add buttons to the sidebar                               |
| `ui.pages`        | `api.ui.addPage`, `api.ui.openPage`          | Add its own pages to the app                             |
| `ui.notify`       | `api.ui.notify`                              | Show notifications                                       |
| `events.instance` | `instance:launch` and `instance:exit` events | Know when you start or close the game                    |
| `events.mods`     | `mod:installed` event                        | Know when content is installed into an instance          |
| `storage`         | `api.storage.get`, `api.storage.set`         | Save its own settings and data                           |
| `instances.read`  | `api.instances.list`                         | See your instances (names, game versions and loaders)    |
| `ui.theme`        | `api.ui.setStyle`, `api.ui.clearStyle`       | Change how the app looks (colors, background and styles) |

Ask only for what you use. Users are more likely to trust a plugin with a short list.

## API reference

### `api.plugin`

Information about your own plugin, read from `plugin.json`:

```js
api.plugin.id // "my-first-plugin"
api.plugin.name // "My First Plugin"
api.plugin.version // "1.0.0"
```

### `api.ui.addSidebarButton(name, icon, onClick)`

Permission: `ui.sidebar`

Adds a button to the left sidebar. `name` is shown as a tooltip, `icon` is one of the [icon names](#icons) and `onClick` runs when the button is clicked. A plugin can add up to 5 buttons. Returns a function that removes the button.

```js
const remove = api.ui.addSidebarButton('Notes', 'book', () => {
	api.ui.openPage('notes')
})

// Later, if you want the button gone:
remove()
```

### `api.ui.addPage(route, title, render)`

Permission: `ui.pages`

Adds a page to the app. `route` is a short name made of lowercase letters, digits and `-` (for example `notes`). `render(container)` is called every time the page is opened. `container` is an empty HTML element: put anything you like into it. If `render` returns a function, Plugrinth calls it when the user leaves the page. A plugin can add up to 10 pages. Returns a function that removes the page.

```js
api.ui.addPage('notes', 'My notes', (container) => {
	const title = document.createElement('h1')
	title.textContent = 'My notes'
	container.append(title)

	const timer = setInterval(() => console.log('page is open'), 1000)
	return () => clearInterval(timer) // runs when the page is closed
})
```

The app's theme colors are available as CSS variables, so your page can match the light and dark themes: `var(--color-base)` (text), `var(--color-secondary)` (muted text), `var(--color-raised-bg)` (cards), `var(--color-button-bg)` (buttons), `var(--color-brand)` (accent green), `var(--color-accent-contrast)` (text on accent) and `var(--radius-md)` (corner radius).

```js
button.style.cssText = `
	padding: 0.5rem 1rem;
	border: none;
	border-radius: var(--radius-md);
	background: var(--color-brand);
	color: var(--color-accent-contrast);
	font-weight: 600;
`
```

### `api.ui.openPage(route)`

Permission: `ui.pages`

Opens one of your own pages, for example from a sidebar button.

```js
api.ui.openPage('notes')
```

### `api.ui.notify(text)`

Permission: `ui.notify`

Shows a notification in the corner of the app, with your plugin's name as the title. Text longer than 500 characters is cut.

```js
api.ui.notify('Backup finished!')
```

### `api.ui.setStyle(css)` and `api.ui.clearStyle()`

Permission: `ui.theme`

`setStyle` adds your CSS to the app. Each call replaces the CSS from the last call, so build the whole stylesheet every time. `clearStyle` removes it. Plugrinth also removes it when the plugin is turned off. The CSS can be up to 3,000,000 characters, which leaves room for a background picture inlined as a `data:` URL.

Most colors in Plugrinth are CSS variables, so a theme mostly sets those:

| Variable                                                                | What it colors                                |
| ----------------------------------------------------------------------- | --------------------------------------------- |
| `--surface-1` to `--surface-5`                                          | Backgrounds, from the darkest to the lightest |
| `--color-brand`                                                         | The accent color (buttons, links, toggles)    |
| `--color-text-primary`, `--color-text-default`, `--color-text-tertiary` | Headings, normal text and hints               |
| `--radius-sm`, `--radius-md`, `--radius-lg`, `--radius-xl`              | Corner rounding                               |

The app's light and dark themes set these variables on `<html>`, so use `:root:root` (it wins over a single `:root`) and `!important`:

```js
api.ui.setStyle(`
	:root:root {
		--color-brand: #ff8c28 !important;
		--radius-lg: 4px !important;
	}
`)
```

Pictures from the internet are allowed (`https:` URLs), and so are `data:` and `blob:` URLs. Fonts from other sites are blocked, so use fonts that are already on the computer. The built-in [Theme Studio](examples/theme-studio/main.js) plugin is a full example.

### `api.events.on(event, handler)`

Permission: depends on the event (see below)

Calls `handler(payload)` every time the event happens. Returns a function that stops listening.

| Event             | Permission        | When                                      | Payload                                    |
| ----------------- | ----------------- | ----------------------------------------- | ------------------------------------------ |
| `instance:launch` | `events.instance` | The game was started                      | `{ instanceId, instanceName }`             |
| `instance:exit`   | `events.instance` | The game was closed                       | `{ instanceId, instanceName }`             |
| `mod:installed`   | `events.mods`     | Mods or other content finished installing | `{ instanceId, instanceName, projectIds }` |

`instanceName` can be `null` if the instance could not be found. `projectIds` is a list of Modrinth project ids.

```js
api.events.on('instance:launch', (event) => {
	api.ui.notify(`Have fun in ${event.instanceName ?? 'Minecraft'}!`)
})

const stop = api.events.on('instance:exit', (event) => {
	console.log('Game closed:', event.instanceId)
})
// stop() to stop listening
```

### `api.storage.get(key)` and `api.storage.set(key, value)`

Permission: `storage`

Saves data that stays after the app is restarted. Each plugin has its own storage; plugins can't read each other's. Both functions return a promise, so use `await` or `.then()`.

- `get` returns the saved value, or `null` if there is none.
- `set` saves any JSON value: strings, numbers, booleans, arrays and objects. Saving `null` or `undefined` deletes the key.
- Keys are up to 256 characters. All data of one plugin together can be up to 1 MB.

```js
const count = (await api.storage.get('launches')) ?? 0
await api.storage.set('launches', count + 1)

await api.storage.set('settings', { theme: 'dark', volume: 0.5 })
const settings = await api.storage.get('settings')

await api.storage.set('settings', null) // delete
```

### `api.instances.list()`

Permission: `instances.read`

Returns a promise with a read-only list of the user's instances:

```js
const instances = await api.instances.list()
// [
//   {
//     id: "...",
//     name: "My Fabric world",
//     gameVersion: "1.21.4",
//     loader: "fabric",          // "vanilla", "fabric", "forge", "quilt" or "neoforge"
//     loaderVersion: "0.16.10",  // or null
//     lastPlayed: "2026-12-19T18:00:00Z" // a date string, or null if never played
//   }
// ]
```

To show `lastPlayed` nicely, use `new Date(instance.lastPlayed).toLocaleString()`.

## Icons

Pass one of these names as the `icon` of `addSidebarButton`. An unknown name shows a plug icon.

`bell`, `book`, `bookmark`, `box`, `calendar`, `camera`, `chart`, `clock`, `code`, `coffee`, `compass`, `cube`, `folder`, `globe`, `heart`, `home`, `image`, `info`, `lightbulb`, `list`, `map-pin`, `message`, `moon`, `paintbrush`, `plug`, `rocket`, `search`, `server`, `shield`, `sparkles`, `star`, `sun`, `terminal`, `user`, `users`, `wrench`

## Debugging

- **The plugin is not in the list.** Check that the folder is directly inside `plugins` and contains `plugin.json`, then click **Reload plugins**.
- **The plugin is "Invalid".** The Plugins page lists what is wrong with `plugin.json`. A common mistake is an `id` that differs from the folder name.
- **The plugin is "Failed".** `main.js` could not be loaded or `activate` threw an error. The error is shown on the plugin's card.
- **Errors while the plugin runs** (in a button click, a page or an event handler) are listed on the plugin's card too. The app keeps working.
- **"... needs the "x" permission"** means you called an API without listing its permission in `plugin.json`. Add it, reload, and approve it again.
- In a development build of Plugrinth (`pnpm app:dev`), `console.log` output is printed in the terminal. Errors point at `plugrinth-plugin://<your-id>/main.js`.

## Make a plugin with an AI assistant (Claude, Codex)

You can ask an AI coding assistant like [Claude Code](https://claude.com/claude-code) or [OpenAI Codex](https://openai.com/codex/) to write a plugin for you. It works best when the assistant can read this file, so it knows the exact API.

### 1. Prepare a folder

1. Open Plugrinth, go to **Settings → Plugins → Open plugins folder**.
2. Create a folder for your plugin there, for example `afk-timer`.
3. Download this file (`PLUGINS.md`) into that folder. The assistant will read it.

### 2. Start the assistant in that folder

- **Claude Code:** open a terminal in the plugin folder and run `claude`, or open the folder in the Claude desktop app.
- **Codex:** open a terminal in the plugin folder and run `codex`, or open the folder in the Codex app or IDE extension.

### 3. Describe the plugin

Tell the assistant what you want, and point it at `PLUGINS.md`. A good request says:

- what the plugin should do, step by step;
- the plugin's `id` (the same as the folder name);
- which buttons, pages and notifications you want;
- that it must use only the API from `PLUGINS.md` and ask only for the permissions it needs.

You can copy this template and change the first part:

```text
Write a Plugrinth plugin in this folder.

What it should do:
- Add a sidebar button with the "clock" icon called "Play time".
- The button opens a page that shows how long I played each instance in total.
- Count the time between "instance:launch" and "instance:exit" and save it with api.storage.
- When I close the game, show a notification like "You played 25 minutes".

Rules:
- Read PLUGINS.md first and use only the API described there.
- The plugin id is "play-time" (the same as this folder's name).
- Create plugin.json and main.js. main.js must be one ES module file with a default export.
- Ask only for the permissions the plugin uses.
- Use the app's CSS variables so the page looks right in light and dark themes.
- Explain at the end how to turn the plugin on in Plugrinth.
```

More ideas to ask for:

- "A plugin that shows a random Minecraft tip as a notification when I start the game."
- "A page with a to-do list for my survival world, saved with api.storage."
- "A page that lists my instances, grouped by mod loader, with the date I last played each one."
- "A sidebar button that opens a page with a stopwatch for speedruns."

### 4. Try it and fix it

1. In Plugrinth, click **Reload plugins**, turn the plugin on and allow its permissions.
2. If something is wrong, copy the error from the plugin's card and paste it to the assistant: "The Plugins page shows this error: ... Please fix it."
3. Click **Reload plugins** after each change.

Read what the assistant wrote before you run it, especially if it uses `fetch` to send data somewhere.

## Security

Plugins run inside the app window. Permissions limit what the plugin API offers, but a plugin is normal JavaScript, so a harmful plugin could still do harmful things. Only install plugins from people you trust, and read the code if you can. Plugrinth shows this warning on the Plugins page as well.
