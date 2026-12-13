<img width="100%" src="./public/banner.png" alt="Discord Quest Studio Banner" />

# Discord Quest Studio

<img align="right" src="./public/logo.png" width="180" alt="Discord Quest Studio logo" />

Cross-platform desktop app (Windows, macOS, and Linux) for completing Discord Quests and broadcasting custom Discord Rich Presence activities — no massive game downloads or anti-cheat installs required.

[![Release](https://img.shields.io/github/v/release/z3i0/discord-quest-studio?style=flat-square&color=5865F2&label=Release)](https://github.com/z3i0/discord-quest-studio/releases/latest)
[![Release Build](https://img.shields.io/github/actions/workflow/status/z3i0/discord-quest-studio/build-release.yaml?branch=main&style=flat-square&label=Release%20Build)](https://github.com/z3i0/discord-quest-studio/actions/workflows/build-release.yaml)
[![Rust Check](https://img.shields.io/github/actions/workflow/status/z3i0/discord-quest-studio/rust-check.yml?branch=main&style=flat-square&label=Rust%20Check)](https://github.com/z3i0/discord-quest-studio/actions/workflows/rust-check.yml)
[![License](https://img.shields.io/github/license/z3i0/discord-quest-studio?style=flat-square&color=38BDF8&label=License)](LICENSE)

Originally inspired by [**markterence/discord-quest-completer**](https://github.com/markterence/discord-quest-completer) by **Mark Terence Tiglao** (MIT License).

> [!NOTE]
> Download the latest installer from [**GitHub Releases**](https://github.com/z3i0/discord-quest-studio/releases/latest). Built-in auto-updates keep the app up to date automatically (configurable in **Settings → General → App Updates**).

<br clear="right" />

## What it does

Discord Quest Studio lets you complete Discord Quests and customize your Discord profile presence cleanly from a lightweight native desktop app:

- **Simulate verified Discord games** — search Discord's full detectable games catalog and run lightweight dummy executables matching the exact game path and binary name.
- **Dynamic game logos on Windows** — automatically fetches, converts, and caches each game's official Discord icon so the open game runner displays the real game logo in the taskbar, title bar, system tray, and runner window (with the app logo as an offline fallback).
- **Custom Activity Studio** — design, preview, save, and launch custom Discord Rich Presence statuses with templates, artwork validation/upload, party info, buttons, and timestamps.
- **Fast & offline-first UI** — locally bundled `Geist Variable` font, instant dark boot screen, lazy-loaded views, clean scrollbar-free interface, and a bundled local game catalog.
- **RPC & Logs Playground** — built-in diagnostics page for inspecting IPC events, storage paths, and application logs.

## Installation

Download the pre-built package for your OS from the [**Releases**](https://github.com/z3i0/discord-quest-studio/releases/latest) page:

- **Windows:** Run the `.exe` (NSIS) or `.msi` installer (requires [WebView2](https://developer.microsoft.com/en-us/microsoft-edge/webview2), preinstalled on Windows 11).
- **macOS:** Open the `.dmg` (Apple Silicon & Intel) and drag **Discord Quest Studio** to Applications.
- **Linux (AppImage):**
  ```bash
  chmod +x Discord.Quest.Studio*.AppImage
  ./Discord.Quest.Studio*.AppImage
  ```
- **Debian / Ubuntu (`.deb`):**
  ```bash
  sudo apt install ./Discord.Quest.Studio*.deb
  ```
- **Fedora / RHEL (`.rpm`):**
  ```bash
  sudo dnf install ./Discord.Quest.Studio*.rpm
  ```

## How to use

1. Open **Discord** and accept your active Quest under **Quests**.
2. Open **Discord Quest Studio**, search for the Quest's game in **Games**, and click **Add**.
3. Select the game from **Selected Games** and click **Play** on one of its executables.
4. Confirm the game appears under **Discord → User Settings → Registered Games** (or in your active status).
5. When your Quest is done, click **Stop** (or close the runner from the system tray).

To broadcast a custom Rich Presence instead, open the **Custom Activity** tab, pick or create a template, and start the session.

## Linux & Snap Discord setup

If you installed Discord via **Snap** (common on Ubuntu), Snap's sandbox prevents Discord from seeing running processes and isolates its IPC socket.

1. Allow Snap Discord to read running processes:
   ```bash
   sudo snap connect discord:system-observe
   ```
2. **Fully restart Discord** (quit from the system tray or run `killall Discord` and reopen it).
3. If using **Custom Activity** (Rich Presence IPC), link Snap's IPC socket:
   ```bash
   ln -sf "$XDG_RUNTIME_DIR/snap.discord/discord-ipc-0" "$XDG_RUNTIME_DIR/discord-ipc-0"
   ```
4. Enable **Share your detected activities with others** in **Discord → User Settings → Activity Privacy**.

> [!TIP]
> If Snap confinement still blocks detection on your distro, installing the official native `.deb` or `.tar.gz` Discord package from [discord.com/download](https://discord.com/download) avoids Snap sandboxing altogether.

## How it works

Discord detects running verified games by checking active executable names, folder structures, and open windows.

- **Lightweight dummy runners:** Instead of downloading full games, Discord Quest Studio copies a tiny platform-native runner (`src-win` on Windows, `.app` bundle + `winit` on macOS, `winit` on Linux) to the exact relative folder path Discord expects.
- **Per-game icon caching (Windows):** Fetches the game's icon from Discord's CDN, converts it to `.ico`, caches it at `games/<app_id>/icon.ico`, and passes it to the Windows runner via `--icon`.
- **Clean local storage:** Linux and macOS store generated runners in the app's local data directory (no elevated permissions needed). Windows portable builds use `./games` next to the executable (falling back to `%LOCALAPPDATA%` if read-only). You can wipe cached catalogs, runners, and icons anytime from **Settings → Storage**.

## Troubleshooting

**AppImage doesn't open on Ubuntu 22.04 / 24.04+:**
- Ubuntu does not preinstall FUSE 2. Either run without FUSE:
  ```bash
  ./Discord.Quest.Studio*.AppImage --appimage-extract-and-run
  ```
  or install FUSE 2 (`sudo apt install libfuse2` on 22.04, `sudo apt install libfuse2t64` on 24.04+), or use the `.deb` package instead.

**Discord doesn't detect the running game:**
- Make sure **Discord → User Settings → Activity Privacy → Share your detected activities with others** is enabled.
- On Ubuntu/Linux with Snap Discord, run `sudo snap connect discord:system-observe` and fully restart Discord.
- Try another executable listed for the same game (non-launcher `.exe` entries usually detect best).

**Old runner or missing game icon on Windows:**
- Open **Settings → Storage → Clear Dummy Games** so runners and cached icons are regenerated cleanly on next launch.

## Technical details

- **Desktop & Backend:** Rust, Tauri v2 (`updater`, `process`, `http`, `dialog`, `opener`), `discord-sdk`, `tokio`, `reqwest`
- **Frontend:** Vue 3, TypeScript, Vite 6, Tailwind CSS v4, `shadcn-vue`, `reka-ui`, `@fontsource-variable/geist`, Lucide Icons
- **Platform Runners:** `src-win` (Rust `no_std` + WinAPI C++), `src-darwin` (Rust + `winit`), `src-linux` (Rust + `winit`)

## Development

Requires [Tauri v2 Prerequisites](https://tauri.app/start/prerequisites/), **Node.js 20+**, and **pnpm**.

```bash
# 1. Install frontend dependencies
pnpm install

# 2. Build and sync the dummy runner for your current OS
pnpm sync:runner

# 3. Start the Tauri dev server
pnpm tauri dev

# Optional: Build a production installer
pnpm tauri build
```

> [!WARNING]
> This tool simulates verified game processes for Discord Quests and custom Rich Presence. Use it at your own risk and be mindful of Discord's Terms of Service. The maintainers are not responsible for any account flags, suspensions, or other consequences.

> [!IMPORTANT]
> This repository is provided strictly for educational purposes and personal use. Discord is a registered trademark of Discord Inc.; this project is not affiliated with, endorsed by, or connected to Discord Inc.

---

Released under the [**MIT License**](LICENSE).
