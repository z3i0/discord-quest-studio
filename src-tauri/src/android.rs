use serde::Serialize;
use std::{fs, path::PathBuf};
use tauri::{path::BaseDirectory, AppHandle, Manager};

#[path = "catalog.rs"]
mod catalog;

#[derive(Debug, Serialize)]
struct CatalogLoadResult {
    count: usize,
    source: String,
}

fn app_data_dir(handle: &AppHandle) -> Result<PathBuf, String> {
    let path = handle
        .path()
        .app_local_data_dir()
        .map_err(|error| format!("Unable to resolve app data directory: {error}"))?;
    fs::create_dir_all(&path)
        .map_err(|error| format!("Unable to create app data directory: {error}"))?;
    Ok(path)
}

fn cache_path(handle: &AppHandle) -> Result<PathBuf, String> {
    Ok(app_data_dir(handle)?.join("gamelist-cache.json"))
}

fn save_catalog_cache(handle: &AppHandle, games: &[catalog::CatalogGame]) -> Result<(), String> {
    let bytes = serde_json::to_vec(games)
        .map_err(|error| format!("Unable to serialize game catalog: {error}"))?;
    fs::write(cache_path(handle)?, bytes)
        .map_err(|error| format!("Unable to save game catalog cache: {error}"))
}

#[tauri::command]
fn get_platform_info() -> serde_json::Value {
    serde_json::json!({
        "platform": "android",
        "architecture": std::env::consts::ARCH,
        "os": std::env::consts::OS,
    })
}

#[tauri::command]
async fn init_gamelist(handle: AppHandle) -> Result<CatalogLoadResult, String> {
    let existing = catalog::catalog_count();
    if existing > 0 {
        return Ok(CatalogLoadResult {
            count: existing,
            source: "memory".to_string(),
        });
    }

    let cached = cache_path(&handle)?;
    if cached.exists() {
        if let Ok(raw) = fs::read_to_string(&cached) {
            if let Ok(games) = catalog::parse_compact_games(&raw) {
                let count = catalog::replace_catalog(games);
                return Ok(CatalogLoadResult {
                    count,
                    source: "cache".to_string(),
                });
            }
        }
    }

    let bundled = handle
        .path()
        .resolve("resources/gamelist.json", BaseDirectory::Resource)
        .map_err(|error| format!("Unable to resolve bundled game catalog: {error}"))?;
    let raw = fs::read_to_string(&bundled)
        .map_err(|error| format!("Unable to read bundled game catalog: {error}"))?;
    let games = catalog::parse_compact_games(&raw)?;
    let count = catalog::replace_catalog(games);
    Ok(CatalogLoadResult {
        count,
        source: "bundled".to_string(),
    })
}

#[tauri::command]
async fn refresh_gamelist(handle: AppHandle, source: String) -> Result<CatalogLoadResult, String> {
    let (url, source_label) = if source == "discord" {
        ("https://discord.com/api/v10/applications/detectable", "discord")
    } else {
        (
            "https://markterence.github.io/discord-quest-completer/detectable.json",
            "mirror",
        )
    };

    let client = tauri_plugin_http::reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .redirect(tauri_plugin_http::reqwest::redirect::Policy::limited(5))
        .build()
        .map_err(|error| format!("Unable to initialize HTTP client: {error}"))?;

    let response = client
        .get(url)
        .send()
        .await
        .map_err(|error| format!("Unable to download game catalog: {error}"))?;

    if !response.status().is_success() {
        return Err(format!("Game catalog server returned HTTP {}", response.status()));
    }

    let raw = response
        .text()
        .await
        .map_err(|error| format!("Unable to read game catalog response: {error}"))?;
    let games = catalog::parse_compact_games(&raw)?;
    save_catalog_cache(&handle, &games)?;
    let count = catalog::replace_catalog(games);

    Ok(CatalogLoadResult {
        count,
        source: source_label.to_string(),
    })
}

#[tauri::command]
fn search_games(query: String, limit: Option<usize>) -> Vec<catalog::CatalogGame> {
    catalog::search_games(&query, limit.unwrap_or(12).min(50))
}

#[tauri::command]
async fn get_storage_info(handle: AppHandle) -> Result<serde_json::Value, String> {
    let app_data = app_data_dir(&handle)?;
    let games_dir = app_data.join("games");
    fs::create_dir_all(&games_dir)
        .map_err(|error| format!("Unable to create app games directory: {error}"))?;
    let cache = cache_path(&handle)?;

    Ok(serde_json::json!({
        "games_dir": games_dir.to_string_lossy(),
        "cache_path": cache.to_string_lossy(),
        "cache_exists": cache.exists(),
        "platform": "android",
    }))
}

#[tauri::command]
async fn clear_gamelist_cache(handle: AppHandle) -> Result<(), String> {
    let cache = cache_path(&handle)?;
    if cache.exists() {
        fs::remove_file(cache)
            .map_err(|error| format!("Unable to remove game catalog cache: {error}"))?;
    }
    Ok(())
}

#[tauri::command]
fn clear_dummy_games() -> Result<(), String> {
    Err("Desktop game runners are managed by the Desktop Companion and cannot be cleared from Android.".to_string())
}

#[tauri::command]
async fn get_custom_activity_status() -> Result<serde_json::Value, String> {
    Ok(serde_json::json!({
        "connected": false,
        "available": false,
        "platform": "android",
        "message": "The official Discord Social SDK Android adapter has not been configured yet."
    }))
}

#[tauri::command]
async fn start_custom_activity(_activity_json: String) -> Result<serde_json::Value, String> {
    Err("Rich Presence publishing is not enabled in this build. It must be connected through the official Discord Social SDK Android RPC transport; no activity was published.".to_string())
}

#[tauri::command]
async fn stop_custom_activity() -> Result<(), String> {
    Err("No Android Rich Presence session is active.".to_string())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_android_apps::init())
        .plugin(tauri_plugin_discord_presence::init())
        .invoke_handler(tauri::generate_handler![
            get_platform_info,
            init_gamelist,
            refresh_gamelist,
            search_games,
            get_storage_info,
            clear_gamelist_cache,
            clear_dummy_games,
            get_custom_activity_status,
            start_custom_activity,
            stop_custom_activity
        ])
        .run(tauri::generate_context!())
        .expect("error while running Discord Quest Studio on Android");
}
