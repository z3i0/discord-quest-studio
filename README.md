<p align="center">
  <img src="public/logo.png" alt="Discord Quest Studio Logo" width="128" height="128" />
</p>

<h1 align="center">Discord Quest Studio</h1>

<p align="center">
  A cross-platform desktop application (Windows, macOS, and Linux) for completing Discord Quests and customizing Discord Rich Presence without installing full games.
</p>

<p align="center">
  <a href="https://github.com/z3i0/discord-quest-studio/actions/workflows/build-release.yaml">
    <img src="https://img.shields.io/github/actions/workflow/status/z3i0/discord-quest-studio/build-release.yaml?branch=main&style=flat&label=release%20build" alt="Release Build Status" />
  </a>
  <a href="https://github.com/z3i0/discord-quest-studio/actions/workflows/rust-check.yml">
    <img src="https://img.shields.io/github/actions/workflow/status/z3i0/discord-quest-studio/rust-check.yml?branch=main&style=flat&label=rust%20check" alt="Rust Check Status" />
  </a>
  <a href="https://github.com/z3i0/discord-quest-studio/releases/latest">
    <img src="https://img.shields.io/github/v/release/z3i0/discord-quest-studio?style=flat" alt="Latest Release" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/github/license/z3i0/discord-quest-studio?style=flat" alt="License" />
  </a>
</p>

---

## ✨ Features

- **Simulate Verified Discord Games:** Complete Discord Quests without downloading or installing massive game files or anti-cheat software.
- **Custom Activity Studio:** Create, preview, save, and launch custom Discord Rich Presence activities with templates, artwork, buttons, and timestamps.
- **Auto-Updates via GitHub Releases:** Built-in Tauri v2 updater checks for new releases on startup and installs updates with live download progress and automatic restart.
- **Cross-Platform Runners:** Dedicated lightweight dummy runners for **Windows** (C++/WinAPI), **macOS** (`.app` bundle), and **Linux** (Rust/winit).
- **Modern UI:** Rebuilt with Vue 3, Tailwind CSS v4, and `shadcn-vue` with dark/light theme support, instant fuzzy search, local game catalog caching, and storage maintenance tools.
- **RPC & Logs Playground:** Built-in diagnostics view for inspecting IPC events and application logs.

---

## 📥 Installation

Download the latest pre-built installer for your platform from the [Releases](https://github.com/z3i0/discord-quest-studio/releases/latest) page:

- **Windows:** `.exe` / `.msi` installer (requires [WebView2](https://developer.microsoft.com/en-us/microsoft-edge/webview2), preinstalled on Windows 11).
- **macOS:** `.dmg` (Apple Silicon & Intel).
- **Linux:** `.AppImage`, `.deb`, or `.rpm`.

Once installed, the app automatically checks GitHub Releases for updates (configurable under **Settings → General → App Updates**).

---

## 🐧 Linux & Discord (Snap) Setup

If you are running **Linux** and installed Discord via **Snap** (common on Ubuntu), Snap's sandbox blocks Discord from seeing running processes and places the Discord IPC socket in a confined directory. Follow these steps so Discord can detect dummy games and Custom Activity RPC:

### 1. Run the App on Linux

- **AppImage:**
  ```bash
  chmod +x Discord.Quest.Studio*.AppImage
  ./Discord.Quest.Studio*.AppImage
  ```
  > On Ubuntu 22.04 / 24.04 where `libfuse2` is not installed by default, either run `./Discord.Quest.Studio*.AppImage --appimage-extract-and-run` or install `sudo apt install libfuse2` (`libfuse2t64` on Ubuntu 24.04+).
- **Debian / Ubuntu (`.deb`):**
  ```bash
  sudo apt install ./Discord.Quest.Studio*.deb
  ```
- **Fedora / RHEL (`.rpm`):**
  ```bash
  sudo dnf install ./Discord.Quest.Studio*.rpm
  ```

### 2. Allow Discord (Snap) to Detect Running Games

Connect the `system-observe` Snap permission so Discord can read running processes:

```bash
sudo snap connect discord:system-observe
```

Then **fully restart Discord** (quit it from the system tray, or run `killall Discord` and reopen Discord).

### 3. Fix Custom Activity (Rich Presence IPC) on Snap Discord

Snap Discord puts its IPC socket in `$XDG_RUNTIME_DIR/snap.discord/discord-ipc-0` instead of `$XDG_RUNTIME_DIR/discord-ipc-0`. Link it before launching Custom Activity:

```bash
ln -sf "$XDG_RUNTIME_DIR/snap.discord/discord-ipc-0" "$XDG_RUNTIME_DIR/discord-ipc-0"
```

### 4. Verify Discord Activity Settings

1. Open **Discord → User Settings → Activity Privacy** and enable **Share your detected activities with others**.
2. Start a game in **Discord Quest Studio** and check **Registered Games** in Discord Settings to confirm it is detected.

> [!TIP]
> If Snap confinement still prevents Quest detection on your distro, installing the official native Discord `.deb` or `.tar.gz` package from [discord.com/download](https://discord.com/download) avoids Snap sandboxing altogether.

---

## ⚙️ How It Works

Discord detects running verified games by checking active process executable names and folder paths. Discord Quest Studio generates a lightweight dummy executable matching the selected verified game's path and launches it in the background so Discord registers the game for Quest progress.

- On **Linux** and **macOS**, dummy game executables are stored in the app's local data directory so installed packages work without elevated permissions.
- On **Windows**, portable builds use `./games` next to the executable and fall back to `%LOCALAPPDATA%` if the directory is read-only.
- You can clear cached catalogs or generated dummy game folders anytime from **Settings → Storage**.

---

## 🛠️ Tech Stack

- **Desktop & Backend:** Rust, Tauri v2 (`tauri-plugin-updater`, `tauri-plugin-process`, `tauri-plugin-http`, `tauri-plugin-dialog`, `tauri-plugin-opener`)
- **Frontend:** Vue 3, TypeScript, Vite, Tailwind CSS v4, `shadcn-vue`, Lucide Icons
- **Platform Runners:** `src-win` (Rust + WinAPI C++), `src-darwin` (Rust), `src-linux` (Rust + `winit`)

---

## 🧑‍💻 Development Setup

### Requirements

- [Tauri v2 Prerequisites](https://tauri.app/start/prerequisites/) (Rust toolchain & platform WebView/GTK dependencies)
- Node.js 20+
- pnpm

### Run Locally

```bash
# 1. Install frontend dependencies
pnpm install

# 2. Build and sync the dummy runner for your current OS
pnpm sync:runner

# 3. Start the Tauri dev server
pnpm tauri dev
```

---

## 🙏 Credits & Attribution

This project is an independent rebuild based on the original open-source project:

- **[markterence/discord-quest-completer](https://github.com/markterence/discord-quest-completer)** by **Mark Terence Tiglao** (MIT License)

Huge thanks to the original author and contributors for the core concept and initial implementation. This rebuild expands on it with a redesigned UI, Custom Activity Studio, cross-platform Linux/macOS/Windows runner improvements, project restructuring, and GitHub Releases auto-updating.

---

## ⚠️ Disclaimer

This tool is intended for educational purposes and personal use. Please respect Discord's Terms of Service, partners, game publishers, and advertisers' rights when using this application.

The creators and maintainers of this project are not liable for any damages, account suspensions, or other consequences that may arise from using this software. Use at your own risk.

Discord is a registered trademark of Discord Inc. It is referenced in this open-source project for descriptive purposes only and does not imply any affiliation, sponsorship, or endorsement by Discord Inc.

---

## 📄 License

[MIT License](LICENSE)
