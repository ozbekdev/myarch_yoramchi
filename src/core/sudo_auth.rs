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

/// Verifies the user's sudo password and authorization on a worker thread via `sudo -k -S -p "" true`.
/// The password is sent only through stdin and is never logged, persisted, or passed as an argument.
pub fn verify_sudo_password(password: String) -> mpsc::Receiver<SudoAuthResult> {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let mut child = match Command::new("sudo")
            .args(["-k", "-S", "-p", "", "true"])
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
            Ok(out) if out.status.success() => SudoAuthResult::Authorized,
            Ok(out) => {
                let stderr = String::from_utf8_lossy(&out.stderr).to_lowercase();
                if stderr.contains("is not in the sudoers file")
                    || stderr.contains("may not run sudo")
                    || stderr.contains("not allowed to execute")
                {
                    SudoAuthResult::NotAllowed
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
