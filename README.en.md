<p align="center"><img src="apps/app-frontend/src/assets/branding/curserinth-mark.svg" width="92" height="92" alt=""></p>

<h1 align="center">Curserinth</h1>

<p align="center">
  A Minecraft Java Edition launcher with Modrinth and CurseForge in one library.<br>
  <a href="https://github.com/OfreyO/code/releases/latest"><strong>Download for Windows x64</strong></a> · <a href="README.md">Русский</a>
</p>

Curserinth is an independent fork of [Modrinth App](https://github.com/modrinth/code/tree/main/apps/app). Switch catalogs without leaving your instance, install compatible files and required dependencies in one click, or choose a specific version. Manage updates for CurseForge-only mods alongside your Modrinth content.

## Getting started

1. Choose the x64 setup program or the standalone `Curserinth.exe` from [Releases](https://github.com/OfreyO/code/releases/latest). Both use the same local data directory. Windows builds are unsigned. Compare the output of `Get-FileHash .\Curserinth.exe -Algorithm SHA256` with the release's `SHA256SUMS.txt`.
2. Sign in with a Microsoft account that owns Minecraft Java Edition and create an instance.
3. To use CurseForge, enter your own [Core API key](https://console.curseforge.com/) under **Settings → CurseForge**, or set `CURSEFORGE_API_KEY` before starting the app. Modrinth works without this key.
4. Open your instance, select **Browse projects**, choose a catalog and click **Install**. Some authors require manual downloads. Relevance uses popularity and title matches within each page, so results may differ from the CurseForge website.

## Privacy and coexistence

The fork uses `%APPDATA%\CursedrinthApp` by default. The spelling is intentional for compatibility. It registers `curserinth://` and leaves `modrinth://` and `.mrpack` associations alone. Launcher upgrades are manual. You can collapse the news feed, and the app remembers your choice.

The launcher removes ad placements and disables usage analytics, Sentry reporting and playtime uploads. Signing in, browsing and installing content still require network access. CurseForge receives file fingerprints for matching. Minecraft and third-party mods have separate privacy settings. A key entered in Settings is stored in the local database. Keep the key, database and backups private.

## Build on Windows

Install [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/), Node.js from [`.nvmrc`](.nvmrc), pnpm from [`package.json`](package.json) and Rust from [`rust-toolchain.toml`](rust-toolchain.toml). Run these commands in PowerShell from the repository root.

```powershell
pnpm install --frozen-lockfile
$env:SQLX_OFFLINE = 'true'
Set-Location apps/app
pnpm exec tauri build --config tauri-release.conf.json --bundles nsis --ci -- --locked
```

Find the app in `target/release` and the installer in `target/release/bundle/nsis`. No API key is required at build time.

## Credits and licensing

Based on [modrinth/code](https://github.com/modrinth/code), maintained as a fork by [OfreyO](https://github.com/OfreyO). Curserinth is independent of Modrinth, CurseForge, Mojang and Microsoft. The [desktop app](apps/app/LICENSE) and [frontend](apps/app-frontend/LICENSE) use GPL-3.0-only. See [COPYING.md](COPYING.md) for package-specific terms.
