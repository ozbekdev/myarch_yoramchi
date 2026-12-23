use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SudoAuthResult {
    Authorized,
    WrongPassword,
    NotAllowed,
    Error,
}

/// Checks if the current user appears to belong to a sudo-capable group (`wheel` or `sudo`).
/// Note: actual authorization is always verified with `sudo` itself.
pub fn user_in_admin_group() -> bool {
    let Ok(out) = Command::new("id").arg("-Gn").output() else {
        return false;
    };
    if !out.status.success() {
        return false;
    }
    let groups = String::from_utf8_lossy(&out.stdout);
    groups
        .split_whitespace()
        .any(|g| g == "wheel" || g == "sudo" || g == "root")
}

/// Clears any cached sudo timestamp completely (`sudo -K`).
fn clear_sudo_timestamp() {
    let _ = Command::new("sudo")
        .arg("-K")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

/// Returns true if `sudo` runs non-interactively without asking for a password
/// (e.g. `NOPASSWD` is configured in sudoers).
fn is_nopasswd_active() -> bool {
    Command::new("sudo")
        .args(["-n", "true"])
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Strictly checks the user's real PAM password using `su` when `sudo` has `NOPASSWD` enabled,
/// so a wrong password is never accepted.
fn verify_via_su(password: &str) -> SudoAuthResult {
    let user = match std::env::var("USER") {
        Ok(u) if !u.trim().is_empty() => u,
        _ => return SudoAuthResult::Error,
    };

    let mut child = match Command::new("su")
        .args(["-s", "/bin/sh", "-c", "true", &user])
        .env("LC_ALL", "C")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(_) => return SudoAuthResult::Error,
    };

    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(password.as_bytes());
        let _ = stdin.write_all(b"\n");
        let _ = stdin.flush();
    }

    match child.wait_with_output() {
        Ok(out) if out.status.success() => SudoAuthResult::Authorized,
        Ok(_) => SudoAuthResult::WrongPassword,
        Err(_) => SudoAuthResult::Error,
    }
}

/// Verifies the user's sudo password and authorization on a worker thread.
/// The password is sent only through stdin and is never logged, persisted, or passed as an argument.
pub fn verify_sudo_password(password: String) -> mpsc::Receiver<SudoAuthResult> {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        // Completely remove any cached sudo timestamp first.
        clear_sudo_timestamp();

        // If NOPASSWD is enabled in sudoers, `sudo -S -v` would accept ANY password without checking it.
        // Fall back to verifying the user's real password via `su`.
        if is_nopasswd_active() {
            let result = verify_via_su(&password);
            drop(password);
            let _ = tx.send(result);
            return;
        }

        let mut child = match Command::new("sudo")
            .args(["-S", "-p", "", "-v"])
            .env("LC_ALL", "C")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
        {
            Ok(c) => c,
            Err(_) => {
                let _ = tx.send(SudoAuthResult::Error);
                return;
            }
        };

        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(password.as_bytes());
            let _ = stdin.write_all(b"\n");
            let _ = stdin.flush();
        }
        drop(password);

        let result = match child.wait_with_output() {
            Ok(out) => {
                let stderr = String::from_utf8_lossy(&out.stderr).to_lowercase();
                if stderr.contains("is not in the sudoers file")
                    || stderr.contains("may not run sudo")
                    || stderr.contains("not allowed to execute")
                {
                    SudoAuthResult::NotAllowed
                } else if stderr.contains("sorry")
                    || stderr.contains("incorrect password")
                    || stderr.contains("authentication failure")
                {
                    SudoAuthResult::WrongPassword
                } else if out.status.success() {
                    SudoAuthResult::Authorized
                } else {
                    SudoAuthResult::WrongPassword
                }
            }
            Err(_) => SudoAuthResult::Error,
        };

        let _ = tx.send(result);
    });

    rx
}
