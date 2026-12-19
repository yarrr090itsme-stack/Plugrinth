## Plugrinth

Plugrinth is a desktop Minecraft launcher with plugin support. It is built with [Tauri](https://tauri.app/) and [Vue](https://vuejs.org/).

Plugrinth is a fork of the [Modrinth App](https://github.com/modrinth/code/tree/main/apps/app) by Rinth, Inc. It is not affiliated with or endorsed by Modrinth. The source code is licensed under the GNU GPL v3, see [LICENSE](./LICENSE) and [COPYING.md](./COPYING.md). This is a modified version: Plugrinth changes started in December 2026 and are listed in this repository's git history.

## Development

### Pre-requisites

Before you begin, ensure you have the following installed on your machine:

- [Node.js](https://nodejs.org/en/)
- [pnpm](https://pnpm.io/)
- [Rust](https://www.rust-lang.org/tools/install)
- [Tauri](https://v2.tauri.app/start/prerequisites/)

### Setup

Follow these steps to set up your development environment:

```bash
pnpm install
pnpm app:dev
```

You should now have a development build of the app running with hot-reloading enabled. Any changes you make to the code will automatically refresh the app.
