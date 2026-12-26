#![cfg(mobile)]

use serde_json::{json, Value};
use tauri::{
    plugin::{Builder, PluginHandle, TauriPlugin},
    AppHandle, Manager, Runtime,
};

struct DiscordPresence<R: Runtime>(PluginHandle<R>);

fn native_error(response: &Value, fallback: &str) -> String {
    response
        .get("message")
        .and_then(Value::as_str)
        .filter(|message| !message.trim().is_empty())
        .unwrap_or(fallback)
        .to_string()
}

async fn call_native<R: Runtime>(
    app: &AppHandle<R>,
    method: &str,
    payload: Value,
) -> Result<Value, String> {
    let plugin = app.state::<DiscordPresence<R>>();
    let response: Value = plugin
        .0
        .run_mobile_plugin_async(method, payload)
        .await
        .map_err(|error| format!("Discord Android bridge failed: {error}"))?;

    if response
        .get("success")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        Ok(response)
    } else {
        Err(native_error(
            &response,
            "The Android Discord presence operation was not successful.",
        ))
    }
}

#[tauri::command(rename_all = "camelCase")]
async fn initialize_discord_presence<R: Runtime>(
    app: AppHandle<R>,
    application_id: String,
) -> Result<Value, String> {
    let id = application_id.trim();
    if !id.bytes().all(|byte| byte.is_ascii_digit()) || !(15..=22).contains(&id.len()) {
        return Err("Discord Application ID must contain 15–22 digits.".to_string());
    }

    call_native(
        &app,
        "initialize",
        json!({ "applicationId": id }),
    )
    .await
}

#[tauri::command(rename_all = "camelCase")]
async fn update_discord_presence<R: Runtime>(
    app: AppHandle<R>,
    activity_json: String,
) -> Result<Value, String> {
    let activity: Value = serde_json::from_str(&activity_json)
        .map_err(|error| format!("Invalid activity configuration: {error}"))?;

    if !activity.is_object() {
        return Err("Activity configuration must be a JSON object.".to_string());
    }

    call_native(
        &app,
        "updatePresence",
        json!({ "activityJson": activity.to_string() }),
    )
    .await
}

#[tauri::command]
async fn clear_discord_presence<R: Runtime>(app: AppHandle<R>) -> Result<Value, String> {
    call_native(&app, "clearPresence", json!({})).await
}

#[tauri::command]
async fn get_discord_presence_status<R: Runtime>(
    app: AppHandle<R>,
) -> Result<Value, String> {
    let plugin = app.state::<DiscordPresence<R>>();
    plugin
        .0
        .run_mobile_plugin_async("getStatus", json!({}))
        .await
        .map_err(|error| format!("Unable to read Discord presence status: {error}"))
}

#[tauri::command]
async fn shutdown_discord_presence<R: Runtime>(app: AppHandle<R>) -> Result<Value, String> {
    call_native(&app, "shutdown", json!({})).await
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("discord-presence")
        .invoke_handler(tauri::generate_handler![
            initialize_discord_presence,
            update_discord_presence,
            clear_discord_presence,
            get_discord_presence_status,
            shutdown_discord_presence
        ])
        .setup(|app, api| {
            #[cfg(target_os = "android")]
            let handle =
                api.register_android_plugin("app.tauri.discordpresence", "DiscordPresencePlugin")?;
            app.manage(DiscordPresence(handle));
            Ok(())
        })
        .build()
}
