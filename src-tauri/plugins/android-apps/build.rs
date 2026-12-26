const COMMANDS: &[&str] = &["list_launchable_apps", "launch_android_app"];

fn main() {
    tauri_plugin::Builder::new(COMMANDS)
        .android_path("android")
        .try_build()
        .expect("failed to build Android apps Tauri plugin");
}
