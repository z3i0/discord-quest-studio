# Android Hybrid Architecture

## Current branch

`feat/android-hybrid-foundation`

This branch establishes an Android-specific Tauri entry point while keeping the existing desktop application isolated and unchanged in behavior.

## Platform split

- `src-tauri/src/lib.rs`: crate entry point and platform dispatcher.
- `src-tauri/src/desktop.rs`: the original desktop backend, moved with its command behavior preserved.
- `src-tauri/src/android.rs`: Android-safe backend commands for platform info, catalog loading/search/refresh, and storage.
- `src-tauri/src/catalog.rs`: shared catalog parser and search index.

The desktop Discord SDK and desktop-only Tauri plugins are target-specific Cargo dependencies and are not linked into the Android target.

## Android foundation currently implemented

- Android-specific Tauri entry point.
- Persistent local quest records in WebView storage.
- Quest create, archive, restore, delete, and manually recorded minutes.
- Explicit notice that local quest records are not Discord-verified progress.
- Existing game catalog parsing, bundled cache loading, online refresh, and search.
- Android PackageManager discovery and launching of installed Android apps.
- Official Discord app handoff from the Quest screen, with the Discord package declared for Android package visibility.
- A mobile Quest compatibility guide based on Discord's published Quest requirements.
- Mobile activity draft editor stored locally.
- Accurate Rich Presence state: publishing remains disabled until the official native SDK adapter exists.
- Android platform and storage diagnostics.
- GitHub Actions APK build workflow.

## Not yet implemented

1. Configure the official Discord Social SDK Android RPC integration by placing the developer-portal AAR at `src-tauri/plugins/discord-presence/android/libs/discord_partner_sdk.aar` and using an Application ID that has Social SDK enabled. The native Kotlin/JNI/C++ bridge is implemented; live publishing still requires that external SDK binary and physical-device verification.
2. Secure QR pairing and authenticated WebSocket transport.
3. Desktop Companion remote command API and mobile remote controls.
4. Real-device verification of Discord handoff and package launching.

These are explicitly not represented as completed or simulated.

## Discord Rich Presence integration notes

Discord documents unauthenticated Rich Presence RPC on Android starting with Social SDK 1.10, provided the Discord Android app is installed and signed in and the application has a valid Discord Application ID.

The official SDK binary distribution and an application-controlled Discord Application ID are external integration requirements. Keep SDK archives and credentials out of source control.

## Quest compatibility

Quest records on Android are personal tracking data only. Discord remains the source of truth for accepted Quest state, verified progress, and rewards. The app must never claim local time records are verified Quest completion. The Quest screen can launch the official Discord Android app and explains that mobile acceptance/tracking is a beta limited to selected Quest cards. Playtime tracking, game streaming, and Cloud Play instructions require Discord Desktop; publisher-reported game actions are quest- and game-dependent. Video Quests are documented for the desktop app or browser client. See [Mobile Quest Compatibility](MOBILE_QUEST_COMPATIBILITY.md).

## Desktop preservation

The original desktop backend and runner behavior remain in `desktop.rs`. The Android target does not compile the desktop-oriented Discord IPC implementation or platform runner commands.
