//! Finds Steam libraries and the games installed in them.
//!
//! Everything comes from files Steam already writes to disk; Ferry never talks
//! to Steam's servers or needs the user's Steam login.

use crate::vdf;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Game {
    pub appid: String,
    pub name: String,
    pub install_dir: PathBuf,
    pub size_bytes: u64,
}

/// Steam tools that show up as "installed apps" but are not games.
const NOT_GAMES: &[&str] = &[
    "Proton",
    "Steam Linux Runtime",
    "Steamworks Common",
    "SteamVR",
];

/// Where Steam usually lives on each OS. Missing paths are skipped later.
pub fn default_steam_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if cfg!(target_os = "windows") {
        for var in ["ProgramFiles(x86)", "ProgramFiles"] {
            if let Some(dir) = std::env::var_os(var) {
                roots.push(PathBuf::from(dir).join("Steam"));
            }
        }
        roots.push(PathBuf::from(r"C:\Program Files (x86)\Steam"));
    } else if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        if cfg!(target_os = "macos") {
            roots.push(home.join("Library/Application Support/Steam"));
        } else {
            roots.push(home.join(".local/share/Steam"));
            roots.push(home.join(".steam/steam"));
            roots.push(home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"));
        }
    }
    roots
}

/// Every library folder a Steam root knows about, including the root itself.
pub fn library_folders(root: &Path) -> Vec<PathBuf> {
    let mut folders = vec![root.to_path_buf()];
    let vdf_path = root.join("steamapps/libraryfolders.vdf");
    if let Some(parsed) = fs::read_to_string(&vdf_path)
        .ok()
        .and_then(|s| vdf::parse(&s).ok())
        && let Some(list) = parsed.get("libraryfolders")
    {
        for (_, folder) in list.entries() {
            if let Some(path) = folder.get("path").and_then(vdf::Value::as_str) {
                folders.push(PathBuf::from(path));
            }
        }
    }
    folders
}

/// Games installed in one library folder, read from its `appmanifest_*.acf` files.
pub fn installed_games(library: &Path) -> Vec<Game> {
    let steamapps = library.join("steamapps");
    let Ok(dir) = fs::read_dir(&steamapps) else {
        return Vec::new();
    };
    let mut games = Vec::new();
    for entry in dir.flatten() {
        let file_name = entry.file_name();
        let file_name = file_name.to_string_lossy();
        if !(file_name.starts_with("appmanifest_") && file_name.ends_with(".acf")) {
            continue;
        }
        let Some(parsed) = fs::read_to_string(entry.path())
            .ok()
            .and_then(|s| vdf::parse(&s).ok())
        else {
            continue;
        };
        let Some(state) = parsed.get("AppState") else {
            continue;
        };
        let field = |k: &str| {
            state
                .get(k)
                .and_then(vdf::Value::as_str)
                .unwrap_or_default()
                .to_string()
        };
        let name = field("name");
        if NOT_GAMES.iter().any(|prefix| name.starts_with(prefix)) {
            continue;
        }
        let install_dir = steamapps.join("common").join(field("installdir"));
        if !install_dir.is_dir() {
            continue;
        }
        games.push(Game {
            appid: field("appid"),
            name,
            install_dir,
            size_bytes: field("SizeOnDisk").parse().unwrap_or(0),
        });
    }
    games
}

/// All games across the given Steam roots, de-duplicated by app id.
///
/// Roots often overlap (`~/.steam/steam` is a symlink to `~/.local/share/Steam`),
/// so library paths are canonicalized before scanning.
pub fn all_games(roots: &[PathBuf]) -> Vec<Game> {
    let mut seen_libraries = HashSet::new();
    let mut seen_apps = HashSet::new();
    let mut games = Vec::new();
    for root in roots {
        for library in library_folders(root) {
            let Ok(canonical) = library.canonicalize() else {
                continue;
            };
            if !seen_libraries.insert(canonical.clone()) {
                continue;
            }
            for game in installed_games(&canonical) {
                if seen_apps.insert(game.appid.clone()) {
                    games.push(game);
                }
            }
        }
    }
    games
}
