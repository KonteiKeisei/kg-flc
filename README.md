<img src="static/logo.png" alt="KLC logo: an orange neon d20" width="120" />

# KLC (Keisei Lightweight Client)

KLC is a small Windows app for joining [Foundry Virtual Tabletop](https://foundryvtt.com/) servers. It opens each server in its own window, without a full web browser around it.

KLC is a fork of [Foundry Lightweight Client (FLC)](https://github.com/phenomen/flc) by Phenomen, and most of what it does comes from there. It is not affiliated with Foundry Gaming LLC.

## Install

Download the `.msi` from the [latest release](https://github.com/KonteiKeisei/kg-flc/releases/latest) and run it.

- Windows may say it does not recognise the app, because the installer has no paid Microsoft certificate. Choose **More info**, then **Run anyway**.
- If FLC or KG FLC is installed, KLC replaces it and keeps your servers, logins and settings.

KLC looks for a newer release when it opens and every six hours after that. It only installs one when you click **Update**.

## Features

- **Servers:** see which servers are online, their Foundry version, game system and player count, and join with one click. Import and export the list.
- **Launch Server:** run a local Foundry server with Node.js and join it.
- **Incognito:** join without keeping logins or other site data.
- **Cameras and microphones:** the device chosen in Foundry is the one that is used. Chromium can otherwise swap a virtual camera for the physical one.
- **Full speed in the background:** Foundry keeps running when its window is covered or minimized, for stream capture and second monitors.
- **Window memory:** each Foundry window opens where you left it.
- **Map cache:** maps from the KG Realms and KG Cities modules are kept on your PC, so they load from there instead of the server. KLC shows how much each one takes and can clear it.

Everything is stored on your PC, and KLC has no analytics.

## Development

You need [Rust](https://www.rust-lang.org/), [Bun](https://bun.sh/) and the [Tauri prerequisites](https://tauri.app/start/prerequisites/).

```bash
git clone https://github.com/KonteiKeisei/kg-flc.git
cd kg-flc
bun install
bun run tauri dev
```

To work on the interface in a browser with sample data:

```bash
bun x vite dev --config preview/preview.config.js
```

Then open http://localhost:1425/__preview.

Release builds are signed for the updater. Without the signing key, build with:

```bash
bun run tauri build --bundles msi --no-sign
```

## License

[MIT](LICENSE.md). The original FLC is copyright (c) 2024 Phenomen.

Built with [Tauri](https://tauri.app/), [Svelte](https://svelte.dev/), [Tailwind CSS](https://tailwindcss.com/), [shadcn-svelte](https://www.shadcn-svelte.com/) and [Lucide](https://lucide.dev/).
