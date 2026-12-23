use std::env;
use std::fs;
use std::process::Command;
use std::sync::mpsc;
use std::thread;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MirrorProtocol {
    Https,
    Http,
    Rsync,
}

impl MirrorProtocol {
    pub const ALL: [Self; 3] = [Self::Https, Self::Http, Self::Rsync];

    pub fn as_arg(self) -> &'static str {
        match self {
            Self::Https => "https",
            Self::Http => "http",
            Self::Rsync => "rsync",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Https => "HTTPS",
            Self::Http => "HTTP",
            Self::Rsync => "RSYNC",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MirrorSort {
    Rate,
    Age,
    Score,
    Delay,
    Country,
}

impl MirrorSort {
    pub const ALL: [Self; 5] = [
        Self::Rate,
        Self::Age,
        Self::Score,
        Self::Delay,
        Self::Country,
    ];

    pub fn as_arg(self) -> &'static str {
        match self {
            Self::Rate => "rate",
            Self::Age => "age",
            Self::Score => "score",
            Self::Delay => "delay",
            Self::Country => "country",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Rate => "rate",
            Self::Age => "age",
            Self::Score => "score",
            Self::Delay => "delay",
            Self::Country => "country",
        }
    }

    pub fn index(self) -> u32 {
        match self {
            Self::Rate => 0,
            Self::Age => 1,
            Self::Score => 2,
            Self::Delay => 3,
            Self::Country => 4,
        }
    }

    pub fn from_index(idx: u32) -> Self {
        Self::ALL.get(idx as usize).copied().unwrap_or(Self::Rate)
    }
}

/// Curated country list matching https://archlinux.org/mirrors/ (used directly or as fallback
/// when `reflector --list-countries` is unavailable).
pub const DEFAULT_COUNTRIES: &[&str] = &[
    "Worldwide",
    "Uzbekistan",
    "Kazakhstan",
    "Kyrgyzstan",
    "Russia",
    "Turkey",
    "Germany",
    "Finland",
    "Netherlands",
    "France",
    "United Kingdom",
    "United States",
    "Poland",
    "Sweden",
    "Switzerland",
    "Italy",
    "Spain",
    "Japan",
    "South Korea",
    "Singapore",
    "India",
    "Canada",
    "Australia",
];

#[derive(Debug, Clone)]
pub struct MirrorQuery {
    pub countries: Vec<String>,
    pub protocols: Vec<MirrorProtocol>,
    pub sort: MirrorSort,
}

#[derive(Debug, Clone)]
pub enum MirrorSearchOutcome {
    Success { content: String, count: usize },
    Error(String),
}

pub fn is_reflector_available() -> bool {
    Command::new("which")
        .arg("reflector")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Runs `reflector --list-countries` when available, otherwise falls back to `DEFAULT_COUNTRIES`.
pub fn load_countries() -> Vec<String> {
    if is_reflector_available() {
        if let Ok(out) = Command::new("reflector").arg("--list-countries").output() {
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout);
                let mut parsed = vec!["Worldwide".to_string()];
                for line in text.lines().skip(2) {
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    // Each line is formatted: "Country Name   CC   count"
                    if let Some((name_part, _)) = trimmed.split_once("  ") {
                        let name = name_part.trim();
                        if !name.is_empty() && !parsed.iter().any(|c| c == name) {
                            parsed.push(name.to_string());
                        }
                    }
                }
                if parsed.len() > 1 {
                    return parsed;
                }
            }
        }
    }
    DEFAULT_COUNTRIES.iter().map(|s| (*s).to_string()).collect()
}

/// Runs `reflector` in a worker thread with the selected parameters and returns the generated mirrorlist.
pub fn fetch_mirrors(query: MirrorQuery) -> mpsc::Receiver<MirrorSearchOutcome> {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let mut cmd = Command::new("reflector");
        let filtered_countries: Vec<&str> = query
            .countries
            .iter()
            .map(String::as_str)
            .filter(|c| !c.is_empty() && *c != "Worldwide")
            .collect();
        if !filtered_countries.is_empty() {
            cmd.args(["--country", &filtered_countries.join(",")]);
        }

        let protocols_arg = if query.protocols.is_empty() {
            "https".to_string()
        } else {
            query
                .protocols
                .iter()
                .map(|p| p.as_arg())
                .collect::<Vec<_>>()
                .join(",")
        };
        cmd.args([
            "--protocol",
            &protocols_arg,
            "--sort",
            query.sort.as_arg(),
            "--latest",
            "20",
        ]);

        let outcome = match cmd.output() {
            Ok(out) if out.status.success() => {
                let content = String::from_utf8_lossy(&out.stdout).to_string();
                let count = content
                    .lines()
                    .filter(|l| l.trim_start().starts_with("Server ="))
                    .count();
                if count == 0 {
                    MirrorSearchOutcome::Error(
                        "No mirrors matched the selected filters.".to_string(),
                    )
                } else {
                    MirrorSearchOutcome::Success { content, count }
                }
            }
            Ok(out) => {
                let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
                MirrorSearchOutcome::Error(if stderr.is_empty() {
                    format!("reflector exited with {:?}", out.status.code())
                } else {
                    stderr
                })
            }
            Err(err) => MirrorSearchOutcome::Error(err.to_string()),
        };

        let _ = tx.send(outcome);
    });

    rx
}

/// Writes the mirrorlist content to a temporary file and returns the shell command to install it
/// to `/etc/pacman.d/mirrorlist`.
pub fn stage_mirrorlist_save_cmd(content: &str) -> Result<String, String> {
    let tmp_path = env::temp_dir().join("yordamchi-mirrorlist");
    fs::write(&tmp_path, content).map_err(|e| e.to_string())?;
    Ok(format!(
        "sudo install -m 644 {} /etc/pacman.d/mirrorlist",
        tmp_path.display()
    ))
}
