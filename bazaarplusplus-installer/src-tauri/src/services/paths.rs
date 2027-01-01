#[cfg(any(target_os = "windows", target_os = "macos"))]
use anyhow::Context as _;
use std::path::{Path, PathBuf};

use crate::config::{
    BAZAAR_DATA_DIRECTORY, COMBAT_REPLAYS_DIRECTORY, COMBAT_REPLAY_VIDEOS_DIRECTORY,
    DATABASE_FILE_NAME, INSTALLER_STATE_DIRECTORY, SCREENSHOTS_DIRECTORY,
};

const OVERLAY_CACHE_DIRECTORY: &str = "stream-overlay-cache";
const OVERLAY_SETTINGS_FILE_NAME: &str = "stream-overlay-crop.json";

pub fn bpp_data_dir(game_path: &Path) -> PathBuf {
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    if let Some(library) = super::tempo::library(game_path) {
        let stable = library.join(BAZAAR_DATA_DIRECTORY);
        let old = game_path.join(BAZAAR_DATA_DIRECTORY);
        if !stable.is_dir() && (old.is_dir() || stable.is_file()) {
            return old;
        }
        return stable;
    }
    game_path.join(BAZAAR_DATA_DIRECTORY)
}

fn existing_directory(path: &Path) -> anyhow::Result<bool> {
    let entry = match std::fs::symlink_metadata(path) {
        Ok(entry) => entry,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(err) => return Err(err.into()),
    };
    anyhow::ensure!(
        entry.is_dir() && !entry.file_type().is_symlink(),
        "Expected a data directory at {}",
        path.display()
    );
    Ok(true)
}

/// Verify the physical target again immediately before migration or Reset.
pub(crate) fn checked_data_root(game: &Path) -> anyhow::Result<PathBuf> {
    let original = game.join(BAZAAR_DATA_DIRECTORY);
    let original_exists = existing_directory(&original)?;
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    if let Some(library) = super::tempo::library(game) {
        let stable = library.join(BAZAAR_DATA_DIRECTORY);
        let stable_exists = existing_directory(&stable)?;
        anyhow::ensure!(!(stable_exists && original_exists),
            "Both {} and {} exist. Back up and consolidate the two Tempo data directories before retrying.",
            stable.display(), original.display());
        if !original_exists {
            return Ok(stable);
        }
    }
    let _ = original_exists;
    Ok(original)
}

pub(crate) fn tempo_migration_pending(game: &Path) -> bool {
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    if let Some(library) = super::tempo::library(game) {
        return game
            .join(BAZAAR_DATA_DIRECTORY)
            .try_exists()
            .unwrap_or(true)
            || existing_directory(&library.join(BAZAAR_DATA_DIRECTORY)).is_err();
    }
    let _ = game;
    false
}

pub(crate) fn migrate_tempo_data(game: &Path) -> anyhow::Result<()> {
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    if let Some(library) = super::tempo::library(game) {
        let source = checked_data_root(game)?;
        let stable = library.join(BAZAAR_DATA_DIRECTORY);
        if source != stable {
            std::fs::rename(&source, &stable).with_context(|| {
                format!(
                    "Could not move {} to {}",
                    source.display(),
                    stable.display()
                )
            })?;
        }
    }
    let _ = game;
    Ok(())
}

pub fn live_overlay_path(game_path: &Path) -> PathBuf {
    bpp_data_dir(game_path).join("live-overlay.json")
}

pub fn database_path(game_path: &Path) -> PathBuf {
    bpp_data_dir(game_path).join(DATABASE_FILE_NAME)
}

pub fn screenshots_dir(game_path: &Path) -> PathBuf {
    screenshots_dir_in(&bpp_data_dir(game_path))
}

pub fn combat_replay_videos_dir(game_path: &Path) -> PathBuf {
    combat_replay_videos_dir_in(&bpp_data_dir(game_path))
}

/// Legacy Roots and the current Data Root use the same relative layout.
pub fn screenshots_dir_in(data_root: &Path) -> PathBuf {
    data_root.join(SCREENSHOTS_DIRECTORY)
}

pub fn combat_replay_videos_dir_in(data_root: &Path) -> PathBuf {
    data_root.join(COMBAT_REPLAY_VIDEOS_DIRECTORY)
}

pub fn combat_replays_dir_in(data_root: &Path) -> PathBuf {
    data_root.join(COMBAT_REPLAYS_DIRECTORY)
}

pub fn installer_cache_dir() -> PathBuf {
    let base = dirs::cache_dir()
        .or_else(dirs::config_dir)
        .or_else(dirs::data_local_dir)
        .unwrap_or_else(std::env::temp_dir);
    base.join(INSTALLER_STATE_DIRECTORY)
}

pub fn overlay_cache_dir() -> PathBuf {
    installer_cache_dir().join(OVERLAY_CACHE_DIRECTORY)
}

pub fn card_catalog_dir() -> PathBuf {
    installer_cache_dir().join("card-catalog")
}

pub fn game_data_dir(game: &Path) -> PathBuf {
    #[cfg(target_os = "macos")]
    return crate::services::tempo::game_bundle(game).join("Contents/Resources/Data");
    #[cfg(not(target_os = "macos"))]
    return game.join("TheBazaar_Data");
}

pub fn game_cache_dir(catalog_game: Option<&Path>) -> Option<PathBuf> {
    let home = dirs::home_dir()?;
    if cfg!(target_os = "macos") {
        Some(home.join("Library/Application Support/com.TempoStorm.TheBazaar/prod/cache"))
    } else if cfg!(target_os = "windows") {
        // Unity's persistentDataPath: LocalLow\<company>\<product>.
        Some(home.join("AppData/LocalLow/Tempo Storm/The Bazaar/prod/cache"))
    } else if cfg!(target_os = "linux") {
        // The Windows game runs under Steam Proton, so Unity's persistentDataPath
        // lives inside the game's wine prefix in its compatdata directory.
        linux_game_cache_dir(&home, catalog_game)
    } else {
        None
    }
}

/// The Bazaar's Steam AppID; its compatdata prefix is preferred over other
/// prefixes that happen to hold a copy of the game's cache.
const THE_BAZAAR_STEAM_APP_ID: &str = "1617400";
const PROTON_CACHE_TAIL: &str = concat!(
    "pfx/drive_c/users/steamuser/AppData/LocalLow/",
    "Tempo Storm/The Bazaar/prod/cache"
);

/// The catalog can extract the archive. History queries need the live SQLite file.
fn linux_game_cache_dir(home: &Path, catalog_game: Option<&Path>) -> Option<PathBuf> {
    let usable = |cache: &Path| {
        if catalog_game.is_some() {
            cache.join("translations/zh-CN.bytes").is_file()
                && (cache.join("GameData.db").is_file() || cache.join("GameData.db.zip").is_file())
        } else {
            cache.join("GameData.db").is_file()
        }
    };
    let selected = catalog_game
        .and_then(Path::parent)
        .filter(|dir| dir.ends_with("steamapps/common"))
        .and_then(Path::parent)
        .map(|dir| dir.join("compatdata"));
    let steam_roots = [
        home.join(".local/share/Steam"),
        home.join(".steam/steam"),
        // Flatpak Steam keeps its data under the sandbox home.
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
        // Snap Steam keeps its data under the snap user directory.
        home.join("snap/steam/common/.local/share/Steam"),
    ];
    let libraries = selected
        .into_iter()
        .chain(steam_roots.map(|root| root.join("steamapps/compatdata")))
        .collect::<Vec<_>>();
    for compatdata in &libraries {
        let game_cache = compatdata
            .join(THE_BAZAAR_STEAM_APP_ID)
            .join(PROTON_CACHE_TAIL);
        if usable(&game_cache) {
            return Some(game_cache);
        }
    }
    for compatdata in libraries {
        for entry in std::fs::read_dir(compatdata)
            .into_iter()
            .flatten()
            .flatten()
        {
            let cache = entry.path().join(PROTON_CACHE_TAIL);
            if usable(&cache) {
                return Some(cache);
            }
        }
    }
    None
}

fn overlay_settings_base_dir() -> PathBuf {
    dirs::config_dir()
        .or_else(dirs::data_local_dir)
        .unwrap_or_else(std::env::temp_dir)
}

pub fn overlay_settings_path() -> PathBuf {
    overlay_settings_base_dir()
        .join(INSTALLER_STATE_DIRECTORY)
        .join(OVERLAY_SETTINGS_FILE_NAME)
}

pub fn ghost_push_dir() -> PathBuf {
    overlay_settings_base_dir()
        .join(INSTALLER_STATE_DIRECTORY)
        .join("ghost-push")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_cache_probe_prefers_the_bazaar_prefix() {
        let home = tempfile::tempdir().unwrap();
        let stale = home
            .path()
            .join(".local/share/Steam/steamapps/compatdata/renamed")
            .join(PROTON_CACHE_TAIL);
        std::fs::create_dir_all(&stale).unwrap();
        std::fs::write(stale.join("GameData.db"), "old").unwrap();
        let steam = home
            .path()
            .join(".var/app/com.valvesoftware.Steam/.local/share/Steam/steamapps/compatdata")
            .join(THE_BAZAAR_STEAM_APP_ID)
            .join(PROTON_CACHE_TAIL);
        std::fs::create_dir_all(&steam).unwrap();
        std::fs::write(steam.join("GameData.db"), "sqlite").unwrap();
        assert_eq!(linux_game_cache_dir(home.path(), None), Some(steam));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_cache_probe_falls_back_to_any_prefix_with_the_cache() {
        let home = tempfile::tempdir().unwrap();
        let steam = home
            .path()
            .join(".steam/steam/steamapps/compatdata/renamed")
            .join(PROTON_CACHE_TAIL);
        std::fs::create_dir_all(&steam).unwrap();
        std::fs::write(steam.join("GameData.db"), "sqlite").unwrap();
        assert_eq!(linux_game_cache_dir(home.path(), None), Some(steam));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn catalog_prefers_the_selected_library_even_with_only_an_archive() {
        let home = tempfile::tempdir().unwrap();
        let library = home.path().join("Steam Library/steamapps");
        let game = library.join("common/The Bazaar");
        let selected = library.join("compatdata/1617400").join(PROTON_CACHE_TAIL);
        let default = home
            .path()
            .join(".local/share/Steam/steamapps/compatdata/1617400")
            .join(PROTON_CACHE_TAIL);
        for cache in [&selected, &default] {
            std::fs::create_dir_all(cache.join("translations")).unwrap();
            std::fs::write(cache.join("translations/zh-CN.bytes"), "zh").unwrap();
        }
        std::fs::write(default.join("GameData.db"), "old").unwrap();
        std::fs::write(selected.join("GameData.db.zip"), "zip").unwrap();
        assert_eq!(
            linux_game_cache_dir(home.path(), Some(&game)),
            Some(selected)
        );
        assert_eq!(linux_game_cache_dir(home.path(), None), Some(default));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_cache_probe_requires_the_game_database() {
        let home = tempfile::tempdir().unwrap();
        let steam = home
            .path()
            .join(".local/share/Steam/steamapps/compatdata")
            .join(THE_BAZAAR_STEAM_APP_ID)
            .join(PROTON_CACHE_TAIL);
        std::fs::create_dir_all(&steam).unwrap();
        assert_eq!(linux_game_cache_dir(home.path(), None), None);
    }

    #[cfg(not(target_os = "linux"))]
    #[test]
    fn non_linux_platforms_have_no_cache_probe() {
        let home = tempfile::tempdir().unwrap();
        assert_eq!(linux_game_cache_dir(home.path(), None), None);
    }
}
