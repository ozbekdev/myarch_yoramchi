use anyhow::{Context, Result};
use std::env;
use std::fs;
use std::path::PathBuf;

use super::{AppConfig, LanguageCode, ThemeMode};

const APP_DIR_NAME: &str = "yordamchi";
const CONFIG_FILE_NAME: &str = "config.toml";

/// Returns `$XDG_CONFIG_HOME/yordamchi/config.toml` or `~/.config/yordamchi/config.toml`.
pub fn config_path() -> PathBuf {
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));

    base.join(APP_DIR_NAME).join(CONFIG_FILE_NAME)
}

fn unquote(s: &str) -> &str {
    let trimmed = s.trim();
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        &trimmed[1..trimmed.len() - 1]
    } else {
        trimmed
    }
}

/// Loads persisted configuration, returning defaults if missing or unreadable.
pub fn load_config() -> AppConfig {
    let path = config_path();
    let Ok(raw) = fs::read_to_string(&path) else {
        return AppConfig::default();
    };

    let mut cfg = AppConfig::default();
    for line in raw.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        match key.trim() {
            "theme" => {
                if let Some(theme) = ThemeMode::from_str(unquote(value)) {
                    cfg.theme = theme;
                }
            }
            "language" => {
                if let Some(lang) = LanguageCode::from_str(unquote(value)) {
                    cfg.language = lang;
                }
            }
            "autostart" => match value.trim() {
                "true" => cfg.autostart = true,
                "false" => cfg.autostart = false,
                _ => {}
            },
            "managed_packages" => {
                let inner = value
                    .trim()
                    .strip_prefix('[')
                    .and_then(|s| s.strip_suffix(']'))
                    .unwrap_or("");
                for item in inner.split(',') {
                    let pkg = unquote(item).trim();
                    if !pkg.is_empty() {
                        cfg.managed_packages.insert(pkg.to_string());
                    }
                }
            }
            _ => {}
        }
    }
    cfg
}

/// Saves configuration cleanly as human-readable TOML.
pub fn save_config(config: &AppConfig) -> Result<()> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create config directory {}", parent.display()))?;
    }

    let pkgs = config
        .managed_packages
        .iter()
        .map(|p| format!("\"{}\"", p))
        .collect::<Vec<_>>()
        .join(", ");

    let serialized = format!(
        "theme = \"{}\"\nlanguage = \"{}\"\nautostart = {}\nmanaged_packages = [{}]\n",
        config.theme.as_str(),
        config.language.as_str(),
        config.autostart,
        pkgs,
    );

    fs::write(&path, serialized)
        .with_context(|| format!("failed to write config file {}", path.display()))?;
    Ok(())
}
