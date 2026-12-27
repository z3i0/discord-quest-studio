# Discord Quest Studio — Android Quest Compatibility

## Scope

The Android app is a mobile companion for the official Discord Quest flow. It does not emulate desktop game processes, spoof Quest progress, write to Discord's private state, or claim rewards. Discord is the only source of truth for acceptance, verified completion, and reward claiming.

Rich Presence is separate from Quests. The Discord Social SDK can publish the activity shown on a profile, but it is not a Quest acceptance, progress, completion, or reward API. Adding the SDK AAR will enable the app's Rich Presence feature only; it will not make desktop-only Quests work on Android.

## What can be completed without a computer?

Discord says that accepting, tracking, and viewing Quests on mobile is in beta and limited to selected Quests. A Quest is suitable for phone-only completion only when that specific Quest appears in the Discord mobile Quest area and the Quest card exposes its mobile acceptance/tracking flow.

Publisher-verified game actions are dependent on the Quest and supported game. The player links their Discord account to the game and completes the requested in-game action; the publisher sends completion information to Discord. Discord notes that processing can delay rewards by up to 36 hours.

## Requirements that are not phone-only

- Playing a game for a specified duration: Discord's Quest FAQ says the Discord desktop app must be running to track progress.
- Streaming a game to a friend in a Discord voice channel: Discord specifies the desktop app.
- Cloud Play Quests: Discord says these can only be completed in the desktop app.
- Video Quests: Discord documents watching in the desktop app or browser client. Do not assume the mobile Discord app supports a given video Quest unless the Quest itself offers the mobile flow.

## Claiming rewards

After Discord marks a Quest complete, use the official Discord mobile Quest Home and its Claim Reward action when available. The Quest Studio local tracker is a personal checklist only; it cannot confirm a Discord reward.

## Sources

- [Discord Quests FAQ](https://support.discord.com/hc/en-us/articles/22225719947543-Discord-Quests-FAQ) (updated August 31, 2026).
- [Discord Cloud Play Quests](https://support.discord.com/hc/en-us/articles/35372187686295-Discord-Cloud-Play-Quests) (updated October 29, 2025).
- [Setting Rich Presence](https://docs.discord.com/developers/discord-social-sdk/development-guides/setting-rich-presence) (Discord Social SDK documentation).

This guide reflects the published documentation at the time of writing. Discord may change beta availability, regional eligibility, or individual Quest requirements. Always follow the instructions shown on the specific Quest card.
