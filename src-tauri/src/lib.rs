// Platform entry point. Keep desktop and Android implementations isolated so
// desktop-only RPC/process dependencies are never compiled into the Android APK.
#[cfg(not(target_os = "android"))]
#[path = "desktop.rs"]
mod platform;

#[cfg(target_os = "android")]
#[path = "android.rs"]
mod platform;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    platform::run();
}
