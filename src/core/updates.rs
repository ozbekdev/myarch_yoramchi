use std::net::{TcpStream, ToSocketAddrs};
use std::process::Command;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpdateCheckResult {
    pub repo_count: usize,
    pub aur_count: usize,
}

impl UpdateCheckResult {
    pub fn total(&self) -> usize {
        self.repo_count + self.aur_count
    }
}

/// Fast, dependency-free check for internet connectivity via TCP handshake (2s timeout).
pub fn has_internet() -> bool {
    let Ok(addrs) = "archlinux.org:443".to_socket_addrs() else {
        return false;
    };
    for addr in addrs {
        if TcpStream::connect_timeout(&addr, Duration::from_secs(2)).is_ok() {
            return true;
        }
    }
    false
}

fn command_exists(bin: &str) -> bool {
    Command::new("which")
        .arg(bin)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn count_non_empty_lines(output: &[u8]) -> usize {
    String::from_utf8_lossy(output)
        .lines()
        .filter(|l| !l.trim().is_empty())
        .count()
}

/// Checks for both official repo (`pacman`/`checkupdates`) and AUR (`paru -Qua`) updates
/// on a background thread when internet is available.
pub fn check_updates_async() -> mpsc::Receiver<Option<UpdateCheckResult>> {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        if !has_internet() {
            let _ = tx.send(None);
            return;
        }

        // Official repository updates: prefer `checkupdates` (safe, no root), fallback to `pacman -Qu`
        let repo_count = if command_exists("checkupdates") {
            Command::new("checkupdates")
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| count_non_empty_lines(&o.stdout))
                .unwrap_or(0)
        } else {
            Command::new("pacman")
                .arg("-Qu")
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| count_non_empty_lines(&o.stdout))
                .unwrap_or(0)
        };

        // AUR updates via `paru -Qua`
        let aur_count = if command_exists("paru") {
            Command::new("paru")
                .arg("-Qua")
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| count_non_empty_lines(&o.stdout))
                .unwrap_or(0)
        } else {
            0
        };

        let _ = tx.send(Some(UpdateCheckResult {
            repo_count,
            aur_count,
        }));
    });

    rx
}

/// Sends a desktop notification using `notify-send` when available (reliable across all Arch WMs/DEs).
pub fn send_desktop_notification(title: &str, body: &str) {
    if command_exists("notify-send") {
        let _ = Command::new("notify-send")
            .args([
                "--app-name=Yordamchi",
                "--icon=yordamchi",
                title,
                body,
            ])
            .spawn();
    }
}
