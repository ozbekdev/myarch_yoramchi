use std::process::Command;
use std::sync::mpsc;
use std::thread;

#[derive(Debug, Clone)]
pub enum CommandOutcome {
    Finished { ok: bool },
}

/// Returns the shell command string for updating pacman mirror cache & system.
pub const PACMAN_UPDATE_CMD: &str = "sudo pacman -Syyu";

/// Returns the shell command string for updating AUR packages via `paru`.
pub const AUR_UPDATE_CMD: &str = "paru -Sua";

/// Builds the AUR install command via `paru`.
pub fn build_install_cmd(packages: &[String]) -> String {
    format!("paru -S --needed {}", packages.join(" "))
}

/// Builds the recommended-package install command via `paru -Syu --needed` so all
/// repository databases and dependencies are synced and installed cleanly.
pub fn build_install_recommended_cmd(packages: &[String]) -> String {
    format!("paru -Syu --needed {}", packages.join(" "))
}

/// Builds the package removal command via `sudo pacman -Rns`.
pub fn build_remove_cmd(packages: &[String]) -> String {
    format!("sudo pacman -Rns {}", packages.join(" "))
}

#[derive(Debug, Clone, Copy)]
struct TerminalSpec {
    bin: &'static str,
    args: &'static [&'static str],
}

const TERMINALS: &[TerminalSpec] = &[
    TerminalSpec { bin: "kitty", args: &["-e"] },
    TerminalSpec { bin: "alacritty", args: &["-e"] },
    TerminalSpec { bin: "ghostty", args: &["-e"] },
    TerminalSpec { bin: "foot", args: &[] },
    TerminalSpec { bin: "wezterm", args: &["start", "--"] },
    TerminalSpec { bin: "konsole", args: &["-e"] },
    TerminalSpec { bin: "xfce4-terminal", args: &["-e"] },
    TerminalSpec { bin: "gnome-terminal", args: &["--"] },
    TerminalSpec { bin: "tilix", args: &["-e"] },
    TerminalSpec { bin: "xterm", args: &["-e"] },
];

fn command_exists(bin: &str) -> bool {
    Command::new("which")
        .arg(bin)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn find_terminal() -> Option<TerminalSpec> {
    TERMINALS.iter().copied().find(|t| command_exists(t.bin))
}

/// Spawns an interactive command inside a detected terminal emulator (or falls back to `pkexec`)
/// on a worker thread and reports completion through the returned channel receiver.
pub fn run_interactive_command(shell_cmd: String) -> mpsc::Receiver<CommandOutcome> {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let wrapped = format!(
            "{cmd}; code=$?; echo; echo \"[exit code: $code]\"; read -r -p \"Enter to close...\" _; exit $code",
            cmd = shell_cmd
        );

        let result = if let Some(term) = find_terminal() {
            let mut cmd = Command::new(term.bin);
            for arg in term.args {
                cmd.arg(arg);
            }
            if term.bin == "xfce4-terminal" {
                cmd.arg(format!("bash -c '{}'", wrapped.replace('\'', "'\\''")));
            } else {
                cmd.args(["bash", "-c", &wrapped]);
            }
            cmd.status()
        } else if command_exists("pkexec") {
            Command::new("pkexec").args(["bash", "-c", &shell_cmd]).status()
        } else {
            let _ = tx.send(CommandOutcome::Finished { ok: false });
            return;
        };

        let ok = result.map(|s| s.success()).unwrap_or(false);
        let _ = tx.send(CommandOutcome::Finished { ok });
    });

    rx
}
