#![cfg(mobile)]

use serde::{Deserialize, Serialize};
use tauri::{
    plugin::{Builder, PluginHandle, TauriPlugin},
    AppHandle, Manager, Runtime,
};

struct AndroidApps<R: Runtime>(PluginHandle<R>);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AndroidApp {
    package_name: String,
    app_name: String,
    is_system_app: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AppsResponse {
    apps: Vec<AndroidApp>,
}

#[derive(Debug, Deserialize)]
struct OperationResponse {
    success: bool,
}

#[tauri::command]
async fn list_launchable_apps<R: Runtime>(app: AppHandle<R>) -> Result<Vec<AndroidApp>, String> {
    let plugin = app.state::<AndroidApps<R>>();
    let response: AppsResponse = plugin
        .0
        .run_mobile_plugin_async("listLaunchableApps", serde_json::json!({}))
        .await
        .map_err(|error| format!("Android package discovery failed: {error}"))?;
    Ok(response.apps)
}

#[tauri::command]
async fn launch_android_app<R: Runtime>(
    app: AppHandle<R>,
    package_name: String,
) -> Result<(), String> {
    let package_name = package_name.trim();
    if package_name.is_empty()
        || package_name.len() > 255
        || !package_name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'.' || byte == b'_')
    {
        return Err("Invalid Android package name.".to_string());
    }

    let plugin = app.state::<AndroidApps<R>>();
    let response: OperationResponse = plugin
        .0
        .run_mobile_plugin_async(
            "launchApp",
            serde_json::json!({ "packageName": package_name }),
        )
        .await
        .map_err(|error| format!("Unable to launch Android app: {error}"))?;

    if response.success {
        Ok(())
    } else {
        Err("Android did not confirm that the application was launched.".to_string())
    }
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("android-apps")
        .invoke_handler(tauri::generate_handler![
            list_launchable_apps,
            launch_android_app
        ])
        .setup(|app, api| {
            #[cfg(target_os = "android")]
            let handle =
                api.register_android_plugin("app.tauri.androidapps", "AndroidAppsPlugin")?;
            app.manage(AndroidApps(handle));
            Ok(())
        })
        .build()
}
