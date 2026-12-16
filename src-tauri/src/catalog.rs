use once_cell::sync::OnceCell;
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::sync::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogExecutable {
    #[serde(default)]
    pub is_launcher: bool,
    pub name: String,
    #[serde(default)]
    pub os: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogGame {
    pub id: String,
    pub name: String,
    #[serde(default, alias = "icon", skip_serializing_if = "Option::is_none")]
    pub icon_hash: Option<String>,
    #[serde(default)]
    pub aliases: Vec<String>,
    #[serde(default)]
    pub executables: Vec<CatalogExecutable>,
}

struct IndexedGame {
    game: CatalogGame,
    name_norm: String,
    aliases_norm: Vec<String>,
    exe_names_norm: Vec<String>,
}

static GAME_CATALOG: OnceCell<RwLock<Vec<IndexedGame>>> = OnceCell::new();

fn catalog_lock() -> &'static RwLock<Vec<IndexedGame>> {
    GAME_CATALOG.get_or_init(|| RwLock::new(Vec::new()))
}

/// Strip trademark/copyright symbols and lowercase for search matching.
fn normalize_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\u{00A9}' | '\u{2122}' | '\u{00AE}' => continue, // © ™ ®
            _ => {
                for lower in ch.to_lowercase() {
                    out.push(lower);
                }
            }
        }
    }
    out
}

/// Parse raw Discord/mirror JSON into compact `CatalogGame` structs,
/// automatically discarding heavy unused fields (e.g. `third_party_skus`,
/// `linked_applications`, `themes`, `cover_image_hash`).
pub fn parse_compact_games(raw_json: &str) -> Result<Vec<CatalogGame>, String> {
    let mut games: Vec<CatalogGame> = serde_json::from_str(raw_json)
        .map_err(|e| format!("Failed to parse game catalog JSON: {}", e))?;

    games.retain(|g| !g.id.is_empty() && !g.name.is_empty());
    for game in &mut games {
        game.aliases.shrink_to_fit();
        game.executables.retain(|e| !e.name.is_empty());
        game.executables.shrink_to_fit();
    }
    games.shrink_to_fit();

    if games.is_empty() {
        return Err("Parsed game catalog is empty".to_string());
    }

    Ok(games)
}

pub fn replace_catalog(games: Vec<CatalogGame>) -> usize {
    let count = games.len();
    let mut indexed = Vec::with_capacity(count);
    for game in games {
        let name_norm = normalize_text(&game.name);
        let aliases_norm: Vec<String> = game.aliases.iter().map(|a| normalize_text(a)).collect();
        let exe_names_norm: Vec<String> = game
            .executables
            .iter()
            .map(|e| e.name.to_lowercase())
            .collect();
        indexed.push(IndexedGame {
            game,
            name_norm,
            aliases_norm,
            exe_names_norm,
        });
    }
    if let Ok(mut guard) = catalog_lock().write() {
        *guard = indexed;
    }
    count
}

pub fn catalog_count() -> usize {
    catalog_lock().read().map(|g| g.len()).unwrap_or(0)
}

#[cfg(any(target_os = "windows", test))]
pub fn get_game_icon_hash(app_id: &str) -> Option<String> {
    let guard = catalog_lock().read().ok()?;
    guard
        .iter()
        .find(|entry| entry.game.id == app_id)
        .and_then(|entry| entry.game.icon_hash.clone())
        .filter(|h| !h.trim().is_empty())
}

fn is_subsequence(needle: &str, haystack: &str) -> bool {
    let mut needle_chars = needle.chars();
    let Some(mut target) = needle_chars.next() else {
        return true;
    };
    for ch in haystack.chars() {
        if ch == target {
            match needle_chars.next() {
                Some(next) => target = next,
                None => return true,
            }
        }
    }
    false
}

/// Zero-allocation scoring against pre-normalized index fields.
fn score_game(entry: &IndexedGame, query_norm: &str, tokens: &[&str]) -> u32 {
    if entry.game.id == query_norm {
        return 1000;
    }

    let name_norm = entry.name_norm.as_str();

    if name_norm == query_norm {
        return 950;
    }
    if name_norm.starts_with(query_norm) {
        return 800;
    }
    if name_norm.contains(query_norm) {
        return 650;
    }
    if tokens.len() > 1 && tokens.iter().all(|tok| name_norm.contains(tok)) {
        return 550;
    }

    let mut best: u32 = 0;

    for alias_norm in &entry.aliases_norm {
        if alias_norm == query_norm {
            best = best.max(520);
        } else if alias_norm.starts_with(query_norm) {
            best = best.max(460);
        } else if alias_norm.contains(query_norm) {
            best = best.max(400);
        } else if tokens.len() > 1 && tokens.iter().all(|tok| alias_norm.contains(tok)) {
            best = best.max(360);
        }
    }

    if best < 300 {
        for exe_norm in &entry.exe_names_norm {
            if exe_norm.contains(query_norm) {
                best = best.max(300);
                break;
            }
        }
    }

    if best == 0 && entry.game.id.contains(query_norm) && query_norm.len() >= 4 {
        best = 250;
    }

    if best == 0 && query_norm.len() >= 3 && is_subsequence(query_norm, name_norm) {
        best = 150;
    }

    best
}

pub fn search_games(query: &str, limit: usize) -> Vec<CatalogGame> {
    let trimmed = query.trim();
    if trimmed.is_empty() || limit == 0 {
        return Vec::new();
    }

    let query_norm = normalize_text(trimmed);
    if query_norm.is_empty() {
        return Vec::new();
    }

    let tokens: Vec<&str> = query_norm.split_whitespace().collect();

    let Ok(guard) = catalog_lock().read() else {
        return Vec::new();
    };

    let mut scored: Vec<(u32, usize, usize)> = Vec::new();
    for (idx, entry) in guard.iter().enumerate() {
        let score = score_game(entry, &query_norm, &tokens);
        if score > 0 {
            scored.push((score, entry.game.name.len(), idx));
        }
    }

    scored.sort_by_key(|&(score, name_len, idx)| {
        (Reverse(score), name_len, guard[idx].game.name.as_str())
    });

    scored
        .into_iter()
        .take(limit)
        .map(|(_, _, idx)| guard[idx].game.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_raw_json() -> &'static str {
        r#"[
            {
                "id": "356875221078245376",
                "name": "Overwatch®",
                "icon_hash": "a60bb76ba4d4acafbd4cb9aad6e61739",
                "aliases": ["OW2"],
                "cover_image_hash": "unused_hash",
                "third_party_skus": [{"distributor": "steam", "id": "2357570"}],
                "executables": [{"is_launcher": false, "name": "overwatch.exe", "os": "win32"}]
            },
            {
                "id": "700136079562375258",
                "name": "VALORANT",
                "aliases": ["Val"],
                "executables": [{"is_launcher": false, "name": "VALORANT-Win64-Shipping.exe", "os": "win32"}]
            },
            {
                "id": "1402418696126992445",
                "name": "League of Legends",
                "aliases": ["LoL"],
                "executables": [{"is_launcher": false, "name": "League of Legends.exe", "os": "win32"}]
            }
        ]"#
    }

    #[test]
    fn parses_compact_and_ignores_extra_fields() {
        let games = parse_compact_games(sample_raw_json()).expect("should parse");
        assert_eq!(games.len(), 3);
        assert_eq!(games[0].name, "Overwatch®");
        assert_eq!(
            games[0].icon_hash.as_deref(),
            Some("a60bb76ba4d4acafbd4cb9aad6e61739")
        );
        assert_eq!(games[1].icon_hash, None);
        assert_eq!(games[0].executables.len(), 1);
    }

    #[test]
    fn searches_by_name_alias_executable_and_id() {
        let games = parse_compact_games(sample_raw_json()).expect("should parse");
        replace_catalog(games);

        assert_eq!(
            get_game_icon_hash("356875221078245376").as_deref(),
            Some("a60bb76ba4d4acafbd4cb9aad6e61739")
        );
        assert_eq!(get_game_icon_hash("700136079562375258"), None);

        let by_name = search_games("overwatch", 5);
        assert_eq!(by_name.len(), 1);
        assert_eq!(by_name[0].id, "356875221078245376");

        let by_alias = search_games("lol", 5);
        assert_eq!(by_alias.len(), 1);
        assert_eq!(by_alias[0].name, "League of Legends");

        let by_exe = search_games("shipping.exe", 5);
        assert_eq!(by_exe.len(), 1);
        assert_eq!(by_exe[0].name, "VALORANT");

        let by_id = search_games("700136079562375258", 5);
        assert_eq!(by_id.len(), 1);
        assert_eq!(by_id[0].name, "VALORANT");
    }
}
