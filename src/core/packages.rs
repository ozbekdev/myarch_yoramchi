use std::collections::BTreeSet;
use std::process::Command;

#[derive(Debug, Clone, Copy)]
pub struct RecommendedApp {
    pub id: &'static str,
    pub packages: &'static [&'static str],
    pub display_name: &'static str,
    pub subtitle: &'static str,
    pub icon_key: AppIcon,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppIcon {
    Chrome,
    Code,
    ChatGpt,
    Claude,
    Telegram,
    Music,
    Antigravity,
    Docker,
}

pub const RECOMMENDED_APPS: [RecommendedApp; 8] = [
    RecommendedApp {
        id: "google-chrome",
        packages: &["google-chrome"],
        display_name: "Google Chrome",
        subtitle: "google-chrome",
        icon_key: AppIcon::Chrome,
    },
    RecommendedApp {
        id: "visual-studio-code-bin",
        packages: &["visual-studio-code-bin"],
        display_name: "Visual Studio Code",
        subtitle: "visual-studio-code-bin",
        icon_key: AppIcon::Code,
    },
    RecommendedApp {
        id: "chatgpt-desktop",
        packages: &["chatgpt-desktop"],
        display_name: "ChatGPT Desktop",
        subtitle: "chatgpt-desktop",
        icon_key: AppIcon::ChatGpt,
    },
    RecommendedApp {
        id: "claude-desktop",
        packages: &["claude-desktop"],
        display_name: "Claude Desktop",
        subtitle: "claude-desktop",
        icon_key: AppIcon::Claude,
    },
    RecommendedApp {
        id: "telegram-desktop-bin",
        packages: &["telegram-desktop-bin"],
        display_name: "Telegram Desktop",
        subtitle: "telegram-desktop-bin",
        icon_key: AppIcon::Telegram,
    },
    RecommendedApp {
        id: "yandex-music",
        packages: &["yandex-music"],
        display_name: "Yandex Music",
        subtitle: "yandex-music",
        icon_key: AppIcon::Music,
    },
    RecommendedApp {
        id: "antigravity",
        packages: &["antigravity"],
        display_name: "Antigravity",
        subtitle: "antigravity",
        icon_key: AppIcon::Antigravity,
    },
    RecommendedApp {
        id: "docker",
        packages: &["containerd", "docker", "docker-buildx", "docker-compose"],
        display_name: "Docker",
        subtitle: "containerd, docker, docker-buildx, docker-compose",
        icon_key: AppIcon::Docker,
    },
];

/// Returns true if `paru` is present in PATH.
pub fn is_paru_available() -> bool {
    Command::new("which")
        .arg("paru")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Queries `pacman -Qq` once and returns the IDs of recommended apps where all packages are installed.
pub fn query_installed_recommended() -> BTreeSet<String> {
    let mut installed = BTreeSet::new();
    let Ok(output) = Command::new("pacman").arg("-Qq").output() else {
        return installed;
    };
    if !output.status.success() {
        return installed;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let system_packages: BTreeSet<&str> = stdout.lines().map(str::trim).collect();

    for app in &RECOMMENDED_APPS {
        if app.packages.iter().all(|pkg| system_packages.contains(pkg)) {
            installed.insert(app.id.to_string());
        }
    }
    installed
}

/// Checks whether a specific package is installed via `pacman -Q <pkg>`.
pub fn is_package_installed(pkg: &str) -> bool {
    Command::new("pacman")
        .args(["-Q", pkg])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}
