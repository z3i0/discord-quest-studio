const COMMANDS: &[&str] = &[
    "initialize_discord_presence",
    "update_discord_presence",
    "clear_discord_presence",
    "get_discord_presence_status",
    "shutdown_discord_presence",
];

fn main() {
    tauri_plugin::Builder::new(COMMANDS)
        .android_path("android")
        .try_build()
        .expect("failed to build Discord presence plugin");
}
