use anyhow::{Context, Result};
use std::env;
use std::fs;
use std::path::PathBuf;

const DESKTOP_FILE_NAME: &str = "yordamchi.desktop";

/// Returns `~/.config/autostart/yordamchi.desktop` (respecting `$XDG_CONFIG_HOME`).
pub fn autostart_file_path() -> PathBuf {
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));

    base.join("autostart").join(DESKTOP_FILE_NAME)
}

/// Returns true if the XDG autostart desktop entry currently exists.
pub fn is_enabled() -> bool {
    autostart_file_path().exists()
}

/// Enables or disables launching Yordamchi at login via XDG autostart.
pub fn set_enabled(enabled: bool) -> Result<()> {
    let path = autostart_file_path();
    if enabled {
        let exe = env::current_exe().context("failed to determine current executable path")?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).with_context(|| {
                format!("failed to create autostart directory {}", parent.display())
            })?;
        }

        let content = format!(
            "[Desktop Entry]\n\
             Type=Application\n\
             Name=Yordamchi\n\
             Comment=Arch Linux system assistant\n\
             Exec={}\n\
             Icon=yordamchi\n\
             Terminal=false\n\
             Categories=System;Utility;\n\
             X-GNOME-Autostart-enabled=true\n",
            exe.display()
        );
        fs::write(&path, content)
            .with_context(|| format!("failed to write autostart file {}", path.display()))?;
    } else if path.exists() {
        fs::remove_file(&path)
            .with_context(|| format!("failed to remove autostart file {}", path.display()))?;
    }
    Ok(())
}
