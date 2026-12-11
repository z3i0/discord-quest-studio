pub use discord_sdk as ds;

/// Application identifier for "Andy's Test App" used in the Discord SDK's
/// examples.
pub struct Client {
    pub discord: ds::Discord,
    #[allow(dead_code)]
    pub wheel: ds::wheel::Wheel,
    #[allow(dead_code)]
    pub user: ds::user::User,
}

/// On Linux, Snap and Flatpak Discord place `discord-ipc-0` inside a sandbox
/// subdirectory instead of `$XDG_RUNTIME_DIR/discord-ipc-0`. Ensure a symlink
/// exists at the standard location so `discord-sdk` can connect seamlessly.
#[cfg(target_os = "linux")]
fn ensure_linux_discord_ipc_socket() {
    use std::os::unix::fs::symlink;
    use std::path::PathBuf;

    let Ok(runtime_dir) = std::env::var("XDG_RUNTIME_DIR") else {
        return;
    };
    let runtime_path = PathBuf::from(runtime_dir);
    let standard_socket = runtime_path.join("discord-ipc-0");

    // If standard socket already exists and is not a broken symlink, nothing to do.
    if standard_socket.exists() {
        return;
    }

    let candidates = [
        runtime_path.join("snap.discord/discord-ipc-0"),
        runtime_path.join("app/com.discordapp.Discord/discord-ipc-0"),
        runtime_path.join("app/com.discordapp.DiscordCanary/discord-ipc-0"),
        runtime_path.join("app/dev.vencord.Vesktop/discord-ipc-0"),
    ];

    for candidate in candidates {
        if candidate.exists() {
            // Remove stale broken symlink if present
            if standard_socket.symlink_metadata().is_ok() {
                let _ = std::fs::remove_file(&standard_socket);
            }
            if let Err(e) = symlink(&candidate, &standard_socket) {
                eprintln!(
                    "Failed to symlink Discord IPC socket {:?} -> {:?}: {}",
                    candidate, standard_socket, e
                );
            } else {
                println!(
                    "Linked Discord IPC socket {:?} -> {:?}",
                    candidate, standard_socket
                );
            }
            break;
        }
    }
}

pub async fn make_client(app_id: ds::AppId, subs: ds::Subscriptions) -> Result<Client, String> {
    #[cfg(target_os = "linux")]
    ensure_linux_discord_ipc_socket();

    println!("Creating Discord client with app ID: {}", app_id);
    let (wheel, handler) = ds::wheel::Wheel::new(Box::new(|err| {
        println!("Error: {:?}", err);
    }));

    let mut user = wheel.user();

    let discord = ds::Discord::new(ds::DiscordApp::PlainId(app_id), subs, Box::new(handler))
        .map_err(|e| format!("Unable to create Discord client: {}", e))?;

    user.0
        .changed()
        .await
        .map_err(|e| format!("Failed waiting for Discord connection: {}", e))?;

    let user = match &*user.0.borrow() {
        ds::wheel::UserState::Connected(user) => user.clone(),
        ds::wheel::UserState::Disconnected(err) => {
            return Err(format!("Failed to connect to Discord: {}", err));
        }
    };

    println!("connected to Discord, local user is {:#?}", user);

    Ok(Client {
        discord,
        wheel,
        user,
    })
}
