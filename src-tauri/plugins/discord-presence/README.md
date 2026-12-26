# Android Discord Rich Presence

This plugin uses the official Discord Social SDK for Android Rich Presence via unauthenticated RPC. It does not use Discord passwords, user tokens, private endpoints, or desktop IPC.

## Requirements

1. A Discord Developer Team and a Discord Application assigned to that team.
2. Discord Social SDK enabled for that application in the Developer Portal.
3. A valid Application ID belonging to that application.
4. The official Android SDK archive downloaded from the application's Social SDK Downloads page.
5. Discord Android installed and signed in on the target device.

Discord documents that Android Rich Presence without account linking is supported by Social SDK 1.10+ when the Discord app is installed and signed in.

## Install the official SDK AAR

Copy the official `discord_partner_sdk.aar` from the SDK download archive to:

`src-tauri/plugins/discord-presence/android/libs/discord_partner_sdk.aar`

Do not commit the SDK archive or AAR to this repository. The plugin detects this file at Gradle configuration time, enables Prefab, links `discord_partner_sdk::discord_partner_sdk` using CMake, and builds the JNI implementation.

When the AAR is absent, CI builds a small native stub. The app reports the SDK as unavailable and refuses to report publish success.

## Build

Run the normal Android build:

```bash
pnpm android:build
```

The UI can prepare and validate activity drafts without the SDK. Publishing and clearing are enabled through the official native bridge only when the AAR is present.

## SDK behavior

- No OAuth or account-linking flow is used for basic Android Rich Presence.
- The app must use its own registered Application ID with the Social SDK enabled.
- Discord Android must be installed and signed in.
- Native publish success is returned only when the Social SDK callback confirms success.
- The SDK callback pump is driven on a dedicated native thread.
