# Building the Android APK

## Requirements

- Node.js 22
- pnpm 8.15.3
- Rust stable with Android targets
- JDK 17
- Android SDK Platform 35
- Android Build Tools 35.0.0
- Android NDK 27.0.12077973
- CMake 3.22.1

## First-time setup

From the repository root:

```bash
pnpm install
pnpm android:init
```

## Development

Connect an Android device with USB debugging enabled or start an emulator:

```bash
pnpm android:dev
```

## APK build

```bash
pnpm android:build
```

Tauri's Android CLI generates the Android Studio project under `src-tauri/gen/android`. The generated project is build output and is recreated by the CI workflow.

## CI artifact

The `Android APK` GitHub Actions workflow runs on pushes to `feat/android-hybrid-foundation` and on manual dispatch. It uploads the produced APK as the artifact `discord-quest-studio-android-apk`.

## Android installed-app bridge

The app includes a local Tauri Android plugin under `src-tauri/plugins/android-apps`. It uses Android `PackageManager` launcher-intent queries to list launchable applications and starts a selected package using its launch intent. The plugin deliberately avoids `QUERY_ALL_PACKAGES`; Android package visibility is restricted to launcher-capable apps.

## Official Discord Rich Presence SDK

The native Kotlin/JNI/C++ plugin is included at `src-tauri/plugins/discord-presence`. For actual publishing, follow its README and provide the official `discord_partner_sdk.aar` obtained from your Discord Developer Portal. The AAR is intentionally not committed. Without it the project builds a native stub and the app reports the SDK as unavailable.

## Current implementation boundaries

The current foundation includes Android UI, local quest records, and the game catalog. Android Rich Presence publishing is intentionally disabled until the official Discord Social SDK Android RPC adapter and SDK binaries are configured. Desktop-only dummy runner behavior remains in the desktop target.
