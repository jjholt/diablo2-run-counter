pub mod app_config;
pub mod zones;

use std::{fs, path::PathBuf};

use app_config::AppConfig;
use zones::ZonesConfig;

use crate::error::AppError;

// ------------------------------------------------------------------ //
//  Config directory
// ------------------------------------------------------------------ //

/// Returns `~/.config/diablo2-counter`, creating it if necessary.
pub fn config_dir() -> Result<PathBuf, AppError> {
    let base = dirs::home_dir().ok_or(AppError::NoHomeDirectory)?;
    let dir = base.join(".config").join("diablo2-counter");
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

// ------------------------------------------------------------------ //
//  AppConfig  load / save
// ------------------------------------------------------------------ //

/// Loads `config.toml`. Creates the file with defaults if it does not exist.
pub fn load_app_config() -> Result<AppConfig, AppError> {
    let path = config_dir()?.join("config.toml");

    if !path.exists() {
        let default = AppConfig::default_config();
        save_app_config(&default)?;
        return Ok(default);
    }

    let raw = fs::read_to_string(&path)?;
    let config: AppConfig = toml::from_str(&raw)?;
    Ok(config)
}

/// Serializes `config` and writes it to `config.toml`.
pub fn save_app_config(config: &AppConfig) -> Result<(), AppError> {
    let path = config_dir()?.join("config.toml");
    let contents = toml::to_string_pretty(config)?;
    fs::write(path, contents)?;
    Ok(())
}

// ------------------------------------------------------------------ //
//  ZonesConfig  load / save
// ------------------------------------------------------------------ //

/// Loads `zones.toml`. Creates the file with defaults if it does not exist.
pub fn load_zones_config() -> Result<ZonesConfig, AppError> {
    let path = config_dir()?.join("zones.toml");

    if !path.exists() {
        let default = ZonesConfig::default_config();
        save_zones_config(&default)?;
        return Ok(default);
    }

    let raw = fs::read_to_string(&path)?;
    let config: ZonesConfig = toml::from_str(&raw)?;
    Ok(config)
}

/// Serializes `config` and writes it to `zones.toml`.
pub fn save_zones_config(config: &ZonesConfig) -> Result<(), AppError> {
    let path = config_dir()?.join("zones.toml");
    let contents = toml::to_string_pretty(config)?;
    fs::write(path, contents)?;
    Ok(())
}
