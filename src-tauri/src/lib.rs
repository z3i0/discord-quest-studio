// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use once_cell::sync::OnceCell;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::{path::BaseDirectory, AppHandle, Emitter, Listener, Manager};

mod catalog;
mod rpc;
mod runner;

// Global static instance of the Discord client (legacy Playground RPC)
static DISCORD_CLIENT: OnceCell<Mutex<Option<rpc::Client>>> = OnceCell::new();
static DISCORD_RPC_LISTENERS: OnceCell<Mutex<Vec<tauri::EventId>>> = OnceCell::new();
static SHARED_HTTP_CLIENT: OnceCell<tauri_plugin_http::reqwest::Client> = OnceCell::new();

fn get_discord_rpc_listeners() -> &'static Mutex<Vec<tauri::EventId>> {
    DISCORD_RPC_LISTENERS.get_or_init(|| Mutex::new(Vec::new()))
}

fn get_shared_http_client() -> Result<&'static tauri_plugin_http::reqwest::Client, String> {
    SHARED_HTTP_CLIENT
        .get_or_try_init(|| {
            tauri_plugin_http::reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(15))
                .redirect(tauri_plugin_http::reqwest::redirect::Policy::limited(5))
                .build()
        })
        .map_err(|e| format!("Failed to build HTTP client: {}", e))
}

struct CustomRpcSession {
    app_id: u64,
    client: rpc::Client,
}

// Dedicated async-safe session for the Custom Activity Studio
static CUSTOM_RPC_SESSION: OnceCell<tokio::sync::Mutex<Option<CustomRpcSession>>> = OnceCell::new();

// Track spawned dummy process PIDs by executable name for reliable cross-platform stopping
static RUNNING_PROCESSES: OnceCell<Mutex<HashMap<String, Vec<u32>>>> = OnceCell::new();

fn get_discord_client() -> &'static Mutex<Option<rpc::Client>> {
    DISCORD_CLIENT.get_or_init(|| Mutex::new(None))
}

fn get_custom_rpc_session() -> &'static tokio::sync::Mutex<Option<CustomRpcSession>> {
    CUSTOM_RPC_SESSION.get_or_init(|| tokio::sync::Mutex::new(None))
}

fn get_running_processes() -> &'static Mutex<HashMap<String, Vec<u32>>> {
    RUNNING_PROCESSES.get_or_init(|| Mutex::new(HashMap::new()))
}

fn runner_resource_name() -> &'static str {
    #[cfg(target_os = "windows")]
    let runner_name = "data/src-win.exe";

    #[cfg(target_os = "linux")]
    let runner_name = "data/src-linux";

    #[cfg(target_os = "macos")]
    let runner_name = "data/src-darwin";

    runner_name
}

fn is_app_bundle(executable_name: &str) -> bool {
    cfg!(target_os = "macos") && executable_name.ends_with(".app")
}

fn bundle_binary_name(app_name: &str) -> String {
    app_name
        .strip_suffix(".app")
        .unwrap_or(app_name)
        .to_string()
}

fn games_root_dir(handle: &AppHandle) -> Result<PathBuf, String> {
    #[cfg(target_os = "windows")]
    {
        if let Ok(exe_path) = env::current_exe() {
            if let Some(exe_dir) = exe_path.parent() {
                let portable_games_dir = exe_dir.join("games");
                if fs::create_dir_all(&portable_games_dir).is_ok() {
                    return Ok(portable_games_dir);
                }
            }
        }
    }

    if let Ok(app_data_dir) = handle.path().app_local_data_dir() {
        let data_games_dir = app_data_dir.join("games");
        fs::create_dir_all(&data_games_dir)
            .map_err(|e| format!("Failed to create games data directory: {}", e))?;
        return Ok(data_games_dir);
    }

    let exe_path = env::current_exe().unwrap_or_default();
    let exe_dir = exe_path.parent().unwrap_or_else(|| Path::new(""));
    let fallback_dir = exe_dir.join("games");
    fs::create_dir_all(&fallback_dir)
        .map_err(|e| format!("Failed to create fallback games directory: {}", e))?;
    Ok(fallback_dir)
}

fn game_folder_path(games_root: &Path, path: &str, app_id: i64) -> PathBuf {
    let mut folder = games_root.join(app_id.to_string());

    for segment in path.split(['/', '\\']) {
        let trimmed = segment.trim();
        if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
            continue;
        }
        folder.push(trimmed);
    }

    folder
}

fn resolve_runner_template(handle: &AppHandle) -> Result<PathBuf, String> {
    handle
        .path()
        .resolve(runner_resource_name(), BaseDirectory::Resource)
        .map_err(|e| format!("Failed to resolve runner template: {}", e))
}

fn make_macos_app_bundle(
    app_bundle_path: &Path,
    app_name: &str,
    display_name: &str,
    runner_template: &Path,
) -> Result<PathBuf, String> {
    let binary_name = bundle_binary_name(app_name);
    let macos_dir = app_bundle_path.join("Contents/MacOS");
    fs::create_dir_all(&macos_dir)
        .map_err(|e| format!("Failed to create app bundle directories: {}", e))?;

    let target_executable_path = macos_dir.join(&binary_name);
    fs::copy(runner_template, &target_executable_path)
        .map_err(|e| format!("Failed to copy dummy executable: {}", e))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = fs::metadata(&target_executable_path)
            .map_err(|e| format!("Failed to read executable permissions: {}", e))?
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&target_executable_path, permissions)
            .map_err(|e| format!("Failed to set executable permissions: {}", e))?;
    }

    let info_plist = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDisplayName</key>
    <string>{display_name}</string>
    <key>CFBundleExecutable</key>
    <string>{binary_name}</string>
    <key>CFBundleIdentifier</key>
    <string>com.z3i0.discordqueststudio.dummy</string>
    <key>CFBundleName</key>
    <string>{display_name}</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>1.0</string>
    <key>CFBundleVersion</key>
    <string>1</string>
</dict>
</plist>
"#
    );

    fs::write(app_bundle_path.join("Contents/Info.plist"), info_plist)
        .map_err(|e| format!("Failed to write Info.plist: {}", e))?;

    Ok(target_executable_path)
}

fn launch_executable_path(game_folder_path: &Path, executable_name: &str) -> PathBuf {
    if is_app_bundle(executable_name) {
        game_folder_path
            .join(executable_name)
            .join("Contents/MacOS")
            .join(bundle_binary_name(executable_name))
    } else {
        game_folder_path.join(executable_name)
    }
}

fn stop_process_name(exec_name: &str) -> String {
    if is_app_bundle(exec_name) {
        bundle_binary_name(exec_name)
    } else {
        exec_name.to_string()
    }
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command(rename_all = "snake_case")]
async fn create_fake_game(
    handle: tauri::AppHandle,
    path: &str,
    executable_name: &str,
    path_len: i64,
    app_id: i64,
    display_name: Option<String>,
) -> Result<String, String> {
    let _ = path_len;
    let games_root = games_root_dir(&handle)?;
    let game_folder_path = game_folder_path(&games_root, path, app_id);

    println!("Game folder path: {:?}", game_folder_path);
    println!(
        "Game full path: {:?}",
        game_folder_path.join(executable_name)
    );

    match fs::create_dir_all(&game_folder_path) {
        Ok(_) => {
            println!("Successfully created directory: {:?}", game_folder_path);
        }
        Err(e) => return Err(format!("Failed to create game folder: {}", e)),
    };

    let resource_path = resolve_runner_template(&handle)?;
    println!("Creating dummy game executable from: {:?}", resource_path);

    if is_app_bundle(executable_name) {
        let app_bundle_path = game_folder_path.join(executable_name);
        let bundle_display_name = display_name
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| bundle_binary_name(executable_name));
        let target_executable_path = make_macos_app_bundle(
            &app_bundle_path,
            executable_name,
            &bundle_display_name,
            &resource_path,
        )?;
        return Ok(format!(
            "Dummy app bundle created at: {:?}",
            target_executable_path
        ));
    }

    let target_executable_path = game_folder_path.join(executable_name);
    match fs::copy(&resource_path, &target_executable_path) {
        Ok(_) => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mut perms = std::fs::metadata(&target_executable_path)
                    .map_err(|e| format!("Failed to get file metadata: {}", e))?
                    .permissions();
                perms.set_mode(0o755);
                std::fs::set_permissions(&target_executable_path, perms)
                    .map_err(|e| format!("Failed to set executable permissions: {}", e))?;
            }

            Ok(format!(
                "Dummy executable copied to: {:?}",
                target_executable_path
            ))
        }
        Err(e) => Err(format!("Failed to copy dummy executable: {}", e)),
    }
}

#[cfg(target_os = "windows")]
const DEFAULT_RUNNER_ICON: &[u8] = include_bytes!("../icons/icon.ico");

#[cfg(any(target_os = "windows", test))]
fn build_ico_from_png(png_bytes: &[u8]) -> Result<Vec<u8>, String> {
    const PNG_SIG: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

    if png_bytes.len() < 24 || png_bytes[..8] != PNG_SIG || &png_bytes[12..16] != b"IHDR" {
        return Err("Invalid PNG image data".to_string());
    }

    let width = u32::from_be_bytes([png_bytes[16], png_bytes[17], png_bytes[18], png_bytes[19]]);
    let height = u32::from_be_bytes([png_bytes[20], png_bytes[21], png_bytes[22], png_bytes[23]]);

    if width == 0 || height == 0 || width > 256 || height > 256 {
        return Err(format!(
            "Unsupported PNG dimensions for ICO: {}x{}",
            width, height
        ));
    }

    let image_size = u32::try_from(png_bytes.len())
        .map_err(|_| "PNG image is too large for ICO".to_string())?;

    let mut ico = Vec::with_capacity(22 + png_bytes.len());
    // ICONDIR header: reserved=0, type=1 (ICO), count=1
    ico.extend_from_slice(&[0, 0, 1, 0, 1, 0]);
    // ICONDIRENTRY (16 bytes)
    ico.push(if width == 256 { 0 } else { width as u8 });
    ico.push(if height == 256 { 0 } else { height as u8 });
    ico.push(0); // bColorCount
    ico.push(0); // bReserved
    ico.extend_from_slice(&1u16.to_le_bytes()); // wPlanes
    ico.extend_from_slice(&32u16.to_le_bytes()); // wBitCount
    ico.extend_from_slice(&image_size.to_le_bytes()); // dwBytesInRes
    ico.extend_from_slice(&22u32.to_le_bytes()); // dwImageOffset (6 + 16)
    ico.extend_from_slice(png_bytes);

    Ok(ico)
}

#[cfg(target_os = "windows")]
fn ensure_default_fallback_icon(games_root: &Path) -> Option<PathBuf> {
    let fallback_path = games_root.join("_default_icon.ico");
    let has_valid_file = fallback_path.exists()
        && fs::metadata(&fallback_path)
            .map(|m| m.len() > 22)
            .unwrap_or(false);
    if !has_valid_file {
        if let Err(e) = fs::create_dir_all(games_root) {
            eprintln!("Failed to create games root for fallback icon: {}", e);
            return None;
        }
        if let Err(e) = fs::write(&fallback_path, DEFAULT_RUNNER_ICON) {
            eprintln!("Failed to write fallback runner icon: {}", e);
            return None;
        }
    }
    Some(fallback_path)
}

#[cfg(target_os = "windows")]
async fn fetch_game_icon_hash_from_discord(app_id: i64) -> Option<String> {
    let client = get_shared_http_client().ok()?;
    let url = format!("https://discord.com/api/v10/applications/{}/rpc", app_id);
    let res = client
        .get(&url)
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .await
        .ok()?;
    if !res.status().is_success() {
        return None;
    }
    let body = res.text().await.ok()?;
    let json: serde_json::Value = serde_json::from_str(&body).ok()?;
    json.get("icon")
        .and_then(|v| v.as_str())
        .or_else(|| json.get("cover_image").and_then(|v| v.as_str()))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

#[cfg(target_os = "windows")]
async fn download_game_icon_png(app_id: i64, icon_hash: &str) -> Result<Vec<u8>, String> {
    let client = get_shared_http_client()?;
    let clean_hash = icon_hash.trim();

    for size in [256u16, 128u16] {
        let url = format!(
            "https://cdn.discordapp.com/app-icons/{}/{}.png?size={}",
            app_id, clean_hash, size
        );
        let res = client
            .get(&url)
            .timeout(std::time::Duration::from_secs(6))
            .send()
            .await
            .map_err(|e| format!("Failed to fetch game icon: {}", e))?;

        if !res.status().is_success() {
            return Err(format!("Discord CDN returned HTTP {}", res.status()));
        }

        let bytes = res
            .bytes()
            .await
            .map_err(|e| format!("Failed to read icon bytes: {}", e))?;

        if let Ok(ico) = build_ico_from_png(&bytes) {
            return Ok(ico);
        }
    }

    Err("Downloaded icon PNG could not be converted to ICO".to_string())
}

#[cfg(target_os = "windows")]
async fn ensure_game_icon(games_root: &Path, app_id: i64) -> Option<PathBuf> {
    let icon_path = games_root.join(app_id.to_string()).join("icon.ico");
    if icon_path.exists()
        && fs::metadata(&icon_path)
            .map(|m| m.len() > 22)
            .unwrap_or(false)
    {
        return Some(icon_path);
    }

    let icon_hash = match catalog::get_game_icon_hash(&app_id.to_string()) {
        Some(hash) => Some(hash),
        None => fetch_game_icon_hash_from_discord(app_id).await,
    };

    if let Some(hash) = icon_hash {
        match download_game_icon_png(app_id, &hash).await {
            Ok(ico_bytes) => {
                if let Some(parent) = icon_path.parent() {
                    if let Err(e) = fs::create_dir_all(parent) {
                        eprintln!("Failed to create icon cache dir: {}", e);
                        return ensure_default_fallback_icon(games_root);
                    }
                }
                match fs::write(&icon_path, ico_bytes) {
                    Ok(_) => return Some(icon_path),
                    Err(e) => eprintln!("Failed to write cached game icon: {}", e),
                }
            }
            Err(e) => eprintln!("Could not download icon for app {}: {}", app_id, e),
        }
    }

    ensure_default_fallback_icon(games_root)
}

#[cfg(target_os = "macos")]
fn launch_macos_app_bundle(app_bundle_path: &Path, title: &str) -> Result<(), String> {
    let mut command = std::process::Command::new("open");
    command
        .arg("-n")
        .arg("-g")
        .arg("-a")
        .arg(app_bundle_path)
        .arg("--args")
        .arg("--title")
        .arg(title);

    command
        .spawn()
        .map_err(|e| format!("Failed to launch app bundle with open: {}", e))?;

    Ok(())
}

#[tauri::command(rename_all = "snake_case")]
async fn run_background_process(
    handle: tauri::AppHandle,
    name: &str,
    path: &str,
    executable_name: &str,
    path_len: i64,
    app_id: i64,
) -> Result<String, String> {
    let _ = path_len;
    let games_root = games_root_dir(&handle)?;
    let game_folder_path = game_folder_path(&games_root, path, app_id);

    if is_app_bundle(executable_name) {
        #[cfg(target_os = "macos")]
        {
            let bundle_path = game_folder_path.join(executable_name);
            launch_macos_app_bundle(&bundle_path, name)?;
            return Ok("App bundle launched successfully".to_string());
        }

        #[cfg(not(target_os = "macos"))]
        {
            let _ = name;
            return Err("App bundle launches are only supported on macOS".to_string());
        }
    }

    let executable_path = launch_executable_path(&game_folder_path, executable_name);
    
    let mut cmd = std::process::Command::new(&executable_path);
    #[cfg(target_os = "windows")]
    if let Some(icon_path) = ensure_game_icon(&games_root, app_id).await {
        cmd.arg("--icon").arg(icon_path);
    }
    cmd.args(["--title", name])
       .current_dir(&game_folder_path);
    
    // Platform-specific process spawning
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0); // Create new process group on Unix
    }
    
    match cmd.spawn() {
        Ok(child) => {
            if let Ok(mut map) = get_running_processes().lock() {
                map.entry(executable_name.to_string())
                    .or_default()
                    .push(child.id());
            }
            Ok("Process started successfully".to_string())
        }
        Err(e) => Err(format!("Failed to start process: {}", e)),
    }
}

#[tauri::command(rename_all = "snake_case")]
async fn stop_process(exec_name: String) -> Result<(), String> {
    let process_name = stop_process_name(&exec_name);

    // First, terminate any tracked PIDs we spawned for this executable
    let tracked_pids = get_running_processes()
        .lock()
        .ok()
        .and_then(|mut map| map.remove(&exec_name))
        .unwrap_or_default();

    let mut stopped_via_pid = false;
    for pid in tracked_pids {
        #[cfg(target_os = "windows")]
        {
            if let Ok(output) = std::process::Command::new("taskkill")
                .args(["/F", "/T", "/PID", &pid.to_string()])
                .output()
            {
                if output.status.success() {
                    stopped_via_pid = true;
                }
            }
        }

        #[cfg(unix)]
        {
            if let Ok(output) = std::process::Command::new("kill")
                .args(["-TERM", &pid.to_string()])
                .output()
            {
                if output.status.success() {
                    stopped_via_pid = true;
                }
            }
        }
    }

    if stopped_via_pid {
        return Ok(());
    }

    #[cfg(target_os = "windows")]
    {
        let output = std::process::Command::new("taskkill")
            .arg("/F")
            .arg("/IM")
            .arg(&process_name)
            .output()
            .map_err(|e| format!("Failed to execute taskkill: {}", e))?;

        if output.status.success() {
            Ok(())
        } else {
            Err(format!(
                "Failed to stop process: {}",
                String::from_utf8_lossy(&output.stderr)
            ))
        }
    }

    #[cfg(target_os = "macos")]
    {
        if is_app_bundle(&exec_name) {
            let bundle_pattern = format!("{}/Contents/MacOS", exec_name);
            let output = std::process::Command::new("pkill")
                .arg("-f")
                .arg(&bundle_pattern)
                .output()
                .map_err(|e| format!("Failed to execute pkill: {}", e))?;

            if output.status.success() {
                return Ok(());
            }
        }

        let output = std::process::Command::new("pkill")
            .arg("-x")
            .arg(&process_name)
            .output()
            .map_err(|e| format!("Failed to execute pkill: {}", e))?;

        if output.status.success() || output.status.code() == Some(1) {
            Ok(())
        } else {
            Err(format!(
                "Failed to stop process: {}",
                String::from_utf8_lossy(&output.stderr)
            ))
        }
    }

    #[cfg(target_os = "linux")]
    {
        let output = std::process::Command::new("pkill")
            .arg("-x")
            .arg(&process_name)
            .output()
            .map_err(|e| format!("Failed to execute pkill: {}", e))?;

        if output.status.success() || output.status.code() == Some(1) {
            // pkill returns 1 if no processes were killed, which is fine
            Ok(())
        } else {
            Err(format!(
                "Failed to stop process: {}",
                String::from_utf8_lossy(&output.stderr)
            ))
        }
    }
}

/// Usage: Calling from JS:
/// ```javascript
/// await invoke('connect_to_discord_rpc_3', json, 'connect' | 'disconnect');
#[tauri::command(rename_all = "snake_case")]
fn connect_to_discord_rpc_3(handle: AppHandle, activity_json: String, action: String) {
    let _ = action;
    let app = handle.clone();

    let event_connecting = "client_connecting";
    let event_connected = "client_connected";
    let event_disconnect = "event_disconnect";

    let activity = runner::parse_activity_json(&activity_json).unwrap();

    let connecting_payload = serde_json::json!({
        "app_id": activity.app_id,
    });

    let _client_option = {
        let mut client_guard = get_discord_client().lock().unwrap();
        // Take the client out, leaving None in its place
        client_guard.take()
        // MutexGuard is dropped here at the end of scope
    };

    // Remove any previously registered disconnect listeners to prevent listener leaks
    if let Ok(mut listeners) = get_discord_rpc_listeners().lock() {
        for id in listeners.drain(..) {
            app.unlisten(id);
        }
    }

    let task = tauri::async_runtime::spawn(async move {
        handle
            .emit(event_connecting, connecting_payload)
            .unwrap_or_else(|e| eprintln!("Failed to emit event: {}", e));

        let client = match runner::set_activity(activity_json).await {
            Ok(client) => client,
            Err(e) => {
                eprintln!("Failed to set activity: {}", e);
                return;
            }
        };

        let connected_payload = serde_json::json!({
            "app_id": activity.app_id,
        });

        {
            let mut client_guard = get_discord_client().lock().unwrap();
            *client_guard = Some(client);
        }

        handle
            .emit(event_connected, connected_payload)
            .unwrap_or_else(|e| {
                eprintln!("Failed to emit event: {}", e);
            });

        let inner_id = handle.listen(event_disconnect, move |_| {
            println!("Disconnecting from Discord RPC inner");
            let _disconnect_task = tauri::async_runtime::spawn(async move {
                let client_option = {
                    let mut client_guard = get_discord_client().lock().unwrap();
                    client_guard.take()
                };
                if let Some(client) = client_option {
                    client.discord.disconnect().await;
                    println!("Disconnected from Discord RPC inner");
                }
            });
        });
        if let Ok(mut listeners) = get_discord_rpc_listeners().lock() {
            listeners.push(inner_id);
        }
    });

    let outer_id = app.listen(event_disconnect, move |_| {
        println!("Disconnecting from Discord RPC...");
        task.abort();
    });
    if let Ok(mut listeners) = get_discord_rpc_listeners().lock() {
        listeners.push(outer_id);
    }
}

#[tauri::command(rename_all = "snake_case")]
async fn start_custom_activity(activity_json: String) -> Result<serde_json::Value, String> {
    let created = runner::create_activity(activity_json)?;
    let app_id = created.app_id;
    let activity_builder = created.activity;

    let mut session_guard = get_custom_rpc_session().lock().await;

    // If already connected with the same Application ID, update in-place without reconnecting
    if let Some(session) = session_guard.as_mut() {
        if session.app_id == app_id {
            let updated = session
                .client
                .discord
                .update_activity(activity_builder)
                .await
                .map_err(|e| format!("Failed to update Discord activity: {}", e))?;

            let accepted_large_image = updated
                .as_ref()
                .and_then(|a| a.assets.as_ref())
                .and_then(|assets| assets.large_image.clone());
            let accepted_small_image = updated
                .as_ref()
                .and_then(|a| a.assets.as_ref())
                .and_then(|assets| assets.small_image.clone());

            return Ok(serde_json::json!({
                "connected": true,
                "app_id": app_id.to_string(),
                "username": session.client.user.username,
                "accepted_large_image": accepted_large_image,
                "accepted_small_image": accepted_small_image,
            }));
        }
    }

    // Disconnect previous session if switching Application IDs
    if let Some(prev) = session_guard.take() {
        prev.client.discord.disconnect().await;
    }

    let client = rpc::make_client(app_id as i64, rpc::ds::Subscriptions::ACTIVITY).await?;
    let updated = client
        .discord
        .update_activity(activity_builder)
        .await
        .map_err(|e| format!("Failed to set Discord activity: {}", e))?;

    let accepted_large_image = updated
        .as_ref()
        .and_then(|a| a.assets.as_ref())
        .and_then(|assets| assets.large_image.clone());
    let accepted_small_image = updated
        .as_ref()
        .and_then(|a| a.assets.as_ref())
        .and_then(|assets| assets.small_image.clone());

    let username = client.user.username.clone();
    *session_guard = Some(CustomRpcSession { app_id, client });

    Ok(serde_json::json!({
        "connected": true,
        "app_id": app_id.to_string(),
        "username": username,
        "accepted_large_image": accepted_large_image,
        "accepted_small_image": accepted_small_image,
    }))
}

#[tauri::command(rename_all = "snake_case")]
async fn stop_custom_activity() -> Result<(), String> {
    let mut session_guard = get_custom_rpc_session().lock().await;
    if let Some(session) = session_guard.take() {
        session.client.discord.disconnect().await;
    }
    Ok(())
}

#[tauri::command(rename_all = "snake_case")]
async fn get_custom_activity_status() -> Result<serde_json::Value, String> {
    let session_guard = get_custom_rpc_session().lock().await;
    if let Some(session) = session_guard.as_ref() {
        Ok(serde_json::json!({
            "connected": true,
            "app_id": session.app_id.to_string(),
            "username": session.client.user.username,
        }))
    } else {
        Ok(serde_json::json!({
            "connected": false,
            "app_id": serde_json::Value::Null,
            "username": serde_json::Value::Null,
        }))
    }
}

#[derive(serde::Serialize, Debug)]
struct ImageValidationResult {
    valid: bool,
    status: String, // "valid" | "warning" | "invalid"
    message: String,
    content_type: Option<String>,
    size_bytes: Option<u64>,
    warnings: Vec<String>,
}

fn validate_discord_image_url_syntax(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("URL is empty.".to_string());
    }
    if trimmed.len() > 256 {
        return Err(format!(
            "URL is too long ({} chars). Discord RPC image URLs must be 256 characters or fewer.",
            trimmed.len()
        ));
    }
    let lower = trimmed.to_lowercase();
    if lower.starts_with("data:") {
        return Err("Base64 data: URLs are not supported by Discord Rich Presence.".to_string());
    }
    if lower.starts_with("http://") {
        return Err("Discord requires HTTPS (https://) image URLs for Rich Presence.".to_string());
    }
    if !lower.starts_with("https://") {
        return Err("Image URL must start with https://.".to_string());
    }

    let without_scheme = &lower["https://".len()..];
    let host_port = without_scheme.split('/').next().unwrap_or("");
    let host = host_port.split(':').next().unwrap_or("");
    if host.is_empty()
        || host == "localhost"
        || host == "127.0.0.1"
        || host == "0.0.0.0"
        || host.starts_with("192.168.")
        || host.starts_with("10.")
    {
        return Err("Local or private network URLs cannot be fetched by Discord's media proxy.".to_string());
    }

    Ok(trimmed.to_string())
}

fn format_bytes_human(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{:.0} KB", bytes as f64 / 1024.0)
    } else {
        format!("{} B", bytes)
    }
}

#[tauri::command(rename_all = "snake_case")]
async fn validate_discord_image_url(url: String) -> Result<ImageValidationResult, String> {
    let clean_url = match validate_discord_image_url_syntax(&url) {
        Ok(u) => u,
        Err(reason) => {
            return Ok(ImageValidationResult {
                valid: false,
                status: "invalid".to_string(),
                message: reason,
                content_type: None,
                size_bytes: None,
                warnings: vec![],
            });
        }
    };

    let client = get_shared_http_client()?;

    // Try HEAD first; fall back to lightweight ranged GET if server rejects HEAD
    let response = match client
        .head(&clean_url)
        .timeout(std::time::Duration::from_secs(8))
        .header(
            tauri_plugin_http::reqwest::header::USER_AGENT,
            "Mozilla/5.0 (compatible; Discordbot/2.0; +https://discordapp.com)",
        )
        .send()
        .await
    {
        Ok(res) if res.status().is_success() => res,
        _ => match client
            .get(&clean_url)
            .timeout(std::time::Duration::from_secs(8))
            .header(
                tauri_plugin_http::reqwest::header::USER_AGENT,
                "Mozilla/5.0 (compatible; Discordbot/2.0; +https://discordapp.com)",
            )
            .header("Range", "bytes=0-4095")
            .send()
            .await
        {
            Ok(res) => res,
            Err(e) => {
                return Ok(ImageValidationResult {
                    valid: false,
                    status: "invalid".to_string(),
                    message: format!("Could not reach image URL: {}", e),
                    content_type: None,
                    size_bytes: None,
                    warnings: vec![],
                });
            }
        },
    };

    let http_status = response.status();
    if !http_status.is_success() {
        return Ok(ImageValidationResult {
            valid: false,
            status: "invalid".to_string(),
            message: format!(
                "Image URL returned HTTP {} — Discord will not be able to load it.",
                http_status.as_u16()
            ),
            content_type: None,
            size_bytes: None,
            warnings: vec![],
        });
    }

    let content_type_raw = response
        .headers()
        .get(tauri_plugin_http::reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.split(';').next().unwrap_or("").trim().to_lowercase());

    let size_bytes = response
        .headers()
        .get(tauri_plugin_http::reqwest::header::CONTENT_RANGE)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.rsplit('/').next())
        .and_then(|n| n.parse::<u64>().ok())
        .or_else(|| response.content_length());

    let supported_types = ["image/png", "image/jpeg", "image/jpg", "image/webp", "image/gif"];
    let mut warnings: Vec<String> = Vec::new();

    let final_url = response.url().as_str().to_string();
    if final_url != clean_url {
        warnings.push("This URL redirects to another address — Discord's image proxy sometimes fails on redirects. Use the final direct image URL if it doesn't appear.".to_string());
    }

    let lower_url = clean_url.to_lowercase();
    if lower_url.contains("cdn.discordapp.com/attachments/")
        || lower_url.contains("media.discordapp.net/attachments/")
    {
        warnings.push("Discord attachment links expire and often fail in Rich Presence. Prefer a permanent host (e.g. i.imgur.com or GitHub raw) or upload to Developer Portal Art Assets.".to_string());
    }

    match content_type_raw.as_deref() {
        Some(ct) if supported_types.contains(&ct) => {
            if let Some(size) = size_bytes {
                if size > 8 * 1024 * 1024 {
                    warnings.push(format!(
                        "File is large ({}). Discord may fail to proxy images over 8 MB.",
                        format_bytes_human(size)
                    ));
                }
            }

            let format_label = ct.strip_prefix("image/").unwrap_or(ct).to_uppercase();
            let size_part = size_bytes
                .map(|s| format!(" ({})", format_bytes_human(s)))
                .unwrap_or_default();

            let (status, message) = if warnings.is_empty() {
                (
                    "valid".to_string(),
                    format!("Compatible {} image{} — ready for Discord RPC.", format_label, size_part),
                )
            } else {
                (
                    "warning".to_string(),
                    format!("{} image{} loaded, with warnings.", format_label, size_part),
                )
            };

            Ok(ImageValidationResult {
                valid: true,
                status,
                message,
                content_type: content_type_raw,
                size_bytes,
                warnings,
            })
        }
        Some("image/svg+xml") => Ok(ImageValidationResult {
            valid: false,
            status: "invalid".to_string(),
            message: "SVG images are not supported by Discord Rich Presence. Use PNG, JPG, WEBP, or GIF.".to_string(),
            content_type: content_type_raw,
            size_bytes,
            warnings: vec![],
        }),
        Some(ct) if ct.starts_with("text/html") => Ok(ImageValidationResult {
            valid: false,
            status: "invalid".to_string(),
            message: "This link points to a webpage (HTML), not a direct image file. Right-click the image and copy its direct image address.".to_string(),
            content_type: content_type_raw,
            size_bytes,
            warnings: vec![],
        }),
        Some(ct) if ct.starts_with("image/") => {
            warnings.push(format!(
                "Image format '{}' may not be supported by Discord's proxy (PNG, JPG, WEBP, GIF are safest).",
                ct
            ));
            Ok(ImageValidationResult {
                valid: true,
                status: "warning".to_string(),
                message: format!("Uncommon image format ({}).", ct),
                content_type: content_type_raw,
                size_bytes,
                warnings,
            })
        }
        Some(ct) => Ok(ImageValidationResult {
            valid: false,
            status: "invalid".to_string(),
            message: format!(
                "URL returned '{}' instead of an image. Use a direct PNG, JPG, WEBP, or GIF link.",
                ct
            ),
            content_type: content_type_raw,
            size_bytes,
            warnings: vec![],
        }),
        Option::None => {
            warnings.push("Server did not return a Content-Type header; verify it is a direct image.".to_string());
            Ok(ImageValidationResult {
                valid: true,
                status: "warning".to_string(),
                message: "URL is reachable, but image type could not be confirmed.".to_string(),
                content_type: None,
                size_bytes,
                warnings,
            })
        }
    }
}

fn image_mime_for_extension(ext: &str) -> Option<&'static str> {
    match ext.to_lowercase().as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "webp" => Some("image/webp"),
        "gif" => Some("image/gif"),
        _ => None,
    }
}

async fn upload_to_freeimage(
    client: &reqwest::Client,
    bytes: Vec<u8>,
    file_name: &str,
    mime: &str,
) -> Result<String, String> {
    let file_part = reqwest::multipart::Part::bytes(bytes)
        .file_name(file_name.to_string())
        .mime_str(mime)
        .map_err(|e| format!("Failed to prepare freeimage upload: {}", e))?;

    let form = reqwest::multipart::Form::new()
        .text("key", "6d207e02198a847aa98d0a2a901485a5")
        .text("action", "upload")
        .text("format", "json")
        .part("source", file_part);

    let res = client
        .post("https://freeimage.host/api/1/upload")
        .multipart(form)
        .send()
        .await
        .map_err(|e| format!("freeimage.host request failed: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("freeimage.host returned HTTP {}", res.status().as_u16()));
    }

    let json: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("freeimage.host invalid JSON: {}", e))?;

    let url = json
        .get("image")
        .and_then(|img| img.get("url").or_else(|| img.get("display_url")))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .unwrap_or_default()
        .to_string();

    if !url.starts_with("https://") {
        return Err("freeimage.host did not return a valid HTTPS image URL.".to_string());
    }

    Ok(url)
}

async fn upload_to_pomf(
    client: &reqwest::Client,
    bytes: Vec<u8>,
    file_name: &str,
    mime: &str,
) -> Result<String, String> {
    let file_part = reqwest::multipart::Part::bytes(bytes)
        .file_name(file_name.to_string())
        .mime_str(mime)
        .map_err(|e| format!("Failed to prepare pomf upload: {}", e))?;

    let form = reqwest::multipart::Form::new().part("files[]", file_part);

    let res = client
        .post("https://pomf2.lain.la/upload.php")
        .multipart(form)
        .send()
        .await
        .map_err(|e| format!("pomf2.lain.la request failed: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("pomf2.lain.la returned HTTP {}", res.status().as_u16()));
    }

    let json: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("pomf2.lain.la invalid JSON: {}", e))?;

    let url = json
        .get("files")
        .and_then(|f| f.get(0))
        .and_then(|item| item.get("url"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .unwrap_or_default()
        .to_string();

    if !url.starts_with("https://") {
        return Err("pomf2.lain.la did not return a valid HTTPS image URL.".to_string());
    }

    Ok(url)
}

async fn upload_to_catbox(
    client: &reqwest::Client,
    bytes: Vec<u8>,
    file_name: &str,
    mime: &str,
) -> Result<String, String> {
    let file_part = reqwest::multipart::Part::bytes(bytes)
        .file_name(file_name.to_string())
        .mime_str(mime)
        .map_err(|e| format!("Failed to prepare catbox upload: {}", e))?;

    let form = reqwest::multipart::Form::new()
        .text("reqtype", "fileupload")
        .part("fileToUpload", file_part);

    let res = client
        .post("https://catbox.moe/user/api.php")
        .multipart(form)
        .send()
        .await
        .map_err(|e| format!("catbox.moe request failed: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("catbox.moe returned HTTP {}", res.status().as_u16()));
    }

    let url = res
        .text()
        .await
        .map_err(|e| format!("catbox.moe read failed: {}", e))?
        .trim()
        .to_string();

    if !url.starts_with("https://") {
        return Err(format!("catbox.moe unexpected response: {}", url));
    }

    Ok(url)
}

#[tauri::command(rename_all = "snake_case")]
async fn upload_activity_image(file_path: String) -> Result<String, String> {
    let path = PathBuf::from(&file_path);
    if !path.exists() || !path.is_file() {
        return Err("Selected image file does not exist.".to_string());
    }

    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default();
    let mime = image_mime_for_extension(ext).ok_or_else(|| {
        "Unsupported image format. Please choose a PNG, JPG, WEBP, or GIF file.".to_string()
    })?;

    let metadata = fs::metadata(&path)
        .map_err(|e| format!("Failed to read image metadata: {}", e))?;
    const MAX_IMAGE_BYTES: u64 = 8 * 1024 * 1024;
    if metadata.len() == 0 {
        return Err("Selected image file is empty.".to_string());
    }
    if metadata.len() > MAX_IMAGE_BYTES {
        return Err(format!(
            "Image is too large ({}). Discord Rich Presence works best with images under 8 MB.",
            format_bytes_human(metadata.len())
        ));
    }

    let bytes = fs::read(&path).map_err(|e| format!("Failed to read image file: {}", e))?;
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("activity-image.png")
        .to_string();

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .http1_only()
        .user_agent("Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36")
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {}", e))?;

    let mut errors: Vec<String> = Vec::new();

    match upload_to_freeimage(&client, bytes.clone(), &file_name, mime).await {
        Ok(url) => return Ok(url),
        Err(e) => errors.push(e),
    }

    match upload_to_pomf(&client, bytes.clone(), &file_name, mime).await {
        Ok(url) => return Ok(url),
        Err(e) => errors.push(e),
    }

    match upload_to_catbox(&client, bytes, &file_name, mime).await {
        Ok(url) => return Ok(url),
        Err(e) => errors.push(e),
    }

    Err(format!("All image hosts failed: {}", errors.join(" | ")))
}

#[derive(serde::Serialize)]
struct CatalogLoadResult {
    count: usize,
    source: String,
}

fn gamelist_cache_path(handle: &AppHandle) -> Option<PathBuf> {
    handle
        .path()
        .app_local_data_dir()
        .ok()
        .map(|dir| dir.join("gamelist-cache.json"))
}

fn save_compact_gamelist_cache(handle: &AppHandle, games: &[catalog::CatalogGame]) {
    if let Some(cache_path) = gamelist_cache_path(handle) {
        if let Some(parent) = cache_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(compact_json) = serde_json::to_vec(games) {
            let _ = fs::write(cache_path, compact_json);
        }
    }
}

fn resolve_bundled_gamelist_path(handle: &AppHandle) -> Option<PathBuf> {
    if let Ok(path) = handle
        .path()
        .resolve("resources/gamelist.json", BaseDirectory::Resource)
    {
        if path.exists() {
            return Some(path);
        }
    }
    let dev_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/gamelist.json");
    if dev_path.exists() {
        return Some(dev_path);
    }
    None
}

async fn fetch_and_store_gamelist(
    handle: &AppHandle,
    url: &str,
    source_label: &str,
) -> Result<CatalogLoadResult, String> {
    let client = get_shared_http_client()?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("HTTP error: {}", res.status()));
    }

    let text = res
        .text()
        .await
        .map_err(|e| format!("Failed to read response body: {}", e))?;

    // Parse into compact structs immediately and drop the raw ~18MB response string
    let games = catalog::parse_compact_games(&text)?;
    drop(text);

    save_compact_gamelist_cache(handle, &games);
    let count = catalog::replace_catalog(games);

    Ok(CatalogLoadResult {
        count,
        source: source_label.to_string(),
    })
}

#[tauri::command(rename_all = "snake_case")]
async fn init_gamelist(handle: AppHandle) -> Result<CatalogLoadResult, String> {
    let existing = catalog::catalog_count();
    if existing > 0 {
        return Ok(CatalogLoadResult {
            count: existing,
            source: "memory".to_string(),
        });
    }

    tauri::async_runtime::spawn_blocking(move || {
        if let Some(cache_path) = gamelist_cache_path(&handle) {
            if cache_path.exists() {
                if let Ok(raw) = fs::read_to_string(&cache_path) {
                    let raw_len = raw.len();
                    if let Ok(games) = catalog::parse_compact_games(&raw) {
                        drop(raw);
                        // Automatically compact legacy ~18MB cache files on disk
                        if raw_len > 5 * 1024 * 1024 {
                            save_compact_gamelist_cache(&handle, &games);
                        }
                        let count = catalog::replace_catalog(games);
                        return Ok(CatalogLoadResult {
                            count,
                            source: "cache".to_string(),
                        });
                    }
                }
            }
        }

        let bundled_path = resolve_bundled_gamelist_path(&handle)
            .ok_or_else(|| "Bundled game catalog resource not found".to_string())?;

        let raw = fs::read_to_string(&bundled_path)
            .map_err(|e| format!("Failed to read bundled game catalog: {}", e))?;
        let games = catalog::parse_compact_games(&raw)?;
        drop(raw);

        let count = catalog::replace_catalog(games);
        Ok(CatalogLoadResult {
            count,
            source: "bundled".to_string(),
        })
    })
    .await
    .map_err(|e| format!("Failed to join catalog init task: {}", e))?
}

#[tauri::command(rename_all = "snake_case")]
async fn refresh_gamelist(
    handle: AppHandle,
    source: String,
) -> Result<CatalogLoadResult, String> {
    match source.as_str() {
        "discord" => {
            fetch_and_store_gamelist(
                &handle,
                "https://discord.com/api/applications/detectable",
                "discord",
            )
            .await
        }
        _ => {
            fetch_and_store_gamelist(
                &handle,
                "https://markterence.github.io/discord-quest-completer/detectable.json",
                "mirror",
            )
            .await
        }
    }
}

#[tauri::command(rename_all = "snake_case")]
fn search_games(query: String, limit: Option<usize>) -> Vec<catalog::CatalogGame> {
    let capped_limit = limit.unwrap_or(12).min(50);
    catalog::search_games(&query, capped_limit)
}

#[tauri::command(rename_all = "snake_case")]
async fn get_storage_info(handle: AppHandle) -> Result<serde_json::Value, String> {
    let games_dir = games_root_dir(&handle)?;
    let cache_path = gamelist_cache_path(&handle);
    let cache_exists = cache_path.as_ref().map(|p| p.exists()).unwrap_or(false);

    Ok(serde_json::json!({
        "games_dir": games_dir.to_string_lossy(),
        "cache_path": cache_path.map(|p| p.to_string_lossy().to_string()).unwrap_or_default(),
        "cache_exists": cache_exists,
        "platform": std::env::consts::OS,
    }))
}

#[tauri::command(rename_all = "snake_case")]
async fn clear_gamelist_cache(handle: AppHandle) -> Result<(), String> {
    if let Some(cache_path) = gamelist_cache_path(&handle) {
        if cache_path.exists() {
            fs::remove_file(&cache_path)
                .map_err(|e| format!("Failed to remove cache file: {}", e))?;
        }
    }
    Ok(())
}

#[tauri::command(rename_all = "snake_case")]
async fn clear_dummy_games(handle: AppHandle) -> Result<(), String> {
    let games_dir = games_root_dir(&handle)?;
    if games_dir.exists() {
        fs::remove_dir_all(&games_dir)
            .map_err(|e| format!("Failed to clear dummy games directory: {}", e))?;
    }
    fs::create_dir_all(&games_dir)
        .map_err(|e| format!("Failed to recreate games directory: {}", e))?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            greet,
            create_fake_game,
            stop_process,
            connect_to_discord_rpc_3,
            start_custom_activity,
            stop_custom_activity,
            get_custom_activity_status,
            validate_discord_image_url,
            upload_activity_image,
            run_background_process,
            get_storage_info,
            clear_gamelist_cache,
            clear_dummy_games,
            init_gamelist,
            refresh_gamelist,
            search_games
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_cross_platform_game_paths() {
        let root = Path::new("/tmp/games");
        let built = game_folder_path(root, r"Binaries\Win64/Sub", 12345);
        assert_eq!(built, PathBuf::from("/tmp/games/12345/Binaries/Win64/Sub"));
    }

    #[test]
    fn skips_traversal_segments_in_game_paths() {
        let root = Path::new("/tmp/games");
        let built = game_folder_path(root, "../escape/./bin", 99);
        assert_eq!(built, PathBuf::from("/tmp/games/99/escape/bin"));
    }

    #[test]
    fn resolves_platform_runner_resource_name() {
        let name = runner_resource_name();
        #[cfg(target_os = "windows")]
        assert_eq!(name, "data/src-win.exe");
        #[cfg(target_os = "linux")]
        assert_eq!(name, "data/src-linux");
        #[cfg(target_os = "macos")]
        assert_eq!(name, "data/src-darwin");
    }

    #[test]
    fn validates_discord_image_url_rules() {
        assert!(validate_discord_image_url_syntax("https://cdn.example.com/icon.png").is_ok());
        assert!(validate_discord_image_url_syntax("http://cdn.example.com/icon.png").is_err());
        assert!(validate_discord_image_url_syntax("https://localhost/icon.png").is_err());
        assert!(validate_discord_image_url_syntax("data:image/png;base64,abc").is_err());
        let too_long = format!("https://example.com/{}.png", "a".repeat(250));
        assert!(validate_discord_image_url_syntax(&too_long).is_err());
    }

    #[test]
    fn maps_supported_image_extensions() {
        assert_eq!(image_mime_for_extension("png"), Some("image/png"));
        assert_eq!(image_mime_for_extension("JPG"), Some("image/jpeg"));
        assert_eq!(image_mime_for_extension("webp"), Some("image/webp"));
        assert_eq!(image_mime_for_extension("gif"), Some("image/gif"));
        assert_eq!(image_mime_for_extension("svg"), None);
    }

    fn fake_png_with_dimensions(width: u32, height: u32) -> Vec<u8> {
        let mut png = Vec::new();
        png.extend_from_slice(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
        png.extend_from_slice(&13u32.to_be_bytes());
        png.extend_from_slice(b"IHDR");
        png.extend_from_slice(&width.to_be_bytes());
        png.extend_from_slice(&height.to_be_bytes());
        png.extend_from_slice(&[8, 6, 0, 0, 0]);
        png
    }

    #[test]
    fn builds_ico_from_128_and_256_pngs() {
        let png128 = fake_png_with_dimensions(128, 128);
        let ico128 = build_ico_from_png(&png128).expect("128x128 PNG should convert");
        assert_eq!(&ico128[0..6], &[0, 0, 1, 0, 1, 0]);
        assert_eq!(ico128[6], 128);
        assert_eq!(ico128[7], 128);
        assert_eq!(&ico128[22..], png128.as_slice());

        let png256 = fake_png_with_dimensions(256, 256);
        let ico256 = build_ico_from_png(&png256).expect("256x256 PNG should convert");
        assert_eq!(ico256[6], 0);
        assert_eq!(ico256[7], 0);
        assert_eq!(&ico256[22..], png256.as_slice());
    }

    #[test]
    fn rejects_invalid_or_oversized_png_for_ico() {
        assert!(build_ico_from_png(b"not-a-png").is_err());
        let png512 = fake_png_with_dimensions(512, 512);
        assert!(build_ico_from_png(&png512).is_err());
    }
}