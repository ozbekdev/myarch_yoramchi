use std::process::Command;
use std::sync::mpsc;
use std::thread;

#[derive(Debug, Clone)]
pub struct AurPackage {
    pub repo: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub installed: bool,
}

#[derive(Debug, Clone)]
pub struct InstalledAurPackage {
    pub name: String,
    pub version: String,
}

/// Queries `pacman -Qm` for all installed foreign (AUR) packages.
pub fn query_installed_aur_packages() -> Vec<InstalledAurPackage> {
    let Ok(output) = Command::new("pacman").arg("-Qm").output() else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let mut pkgs: Vec<InstalledAurPackage> = text
        .lines()
        .filter_map(|line| {
            let mut parts = line.split_whitespace();
            let name = parts.next()?.to_string();
            let version = parts.next().unwrap_or("").to_string();
            Some(InstalledAurPackage { name, version })
        })
        .collect();
    pkgs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    pkgs
}

#[derive(Debug, Clone)]
pub enum AurSearchOutcome {
    Success(Vec<AurPackage>),
    Error(String),
}

const MAX_RESULTS: usize = 60;

/// Runs `paru -Ss --color=never <terms...>` on a background thread, splitting multi-word queries
/// into separate tokens so both package names (e.g. `android-studio`) and descriptions match.
pub fn search_packages(query: String) -> mpsc::Receiver<AurSearchOutcome> {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let terms: Vec<&str> = query.split_whitespace().collect();
        if terms.is_empty() {
            let _ = tx.send(AurSearchOutcome::Success(Vec::new()));
            return;
        }

        let mut cmd = Command::new("paru");
        cmd.args(["-Ss", "--color=never"]);
        cmd.args(&terms);

        let outcome = match cmd.output() {
            Ok(out) if out.status.success() => {
                let text = String::from_utf8_lossy(&out.stdout);
                let mut parsed = parse_paru_output(&text);
                rank_results(&mut parsed, &query, &terms);
                parsed.truncate(MAX_RESULTS);
                AurSearchOutcome::Success(parsed)
            }
            Ok(out) => {
                let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
                let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if stderr.is_empty() && stdout.is_empty() {
                    AurSearchOutcome::Success(Vec::new())
                } else {
                    AurSearchOutcome::Error(if stderr.is_empty() { stdout } else { stderr })
                }
            }
            Err(err) => AurSearchOutcome::Error(err.to_string()),
        };

        let _ = tx.send(outcome);
    });

    rx
}

/// Prioritizes exact and hyphenated package name matches over description-only matches.
fn rank_results(results: &mut [AurPackage], raw_query: &str, terms: &[&str]) {
    let q_lower = raw_query.trim().to_lowercase();
    let slug = terms
        .iter()
        .map(|t| t.to_lowercase())
        .collect::<Vec<_>>()
        .join("-");

    results.sort_by_key(|pkg| {
        let name = pkg.name.to_lowercase();
        let desc = pkg.description.to_lowercase();
        let tier = if name == slug || name == q_lower {
            0
        } else if name.starts_with(&slug) || name.starts_with(&q_lower) {
            1
        } else if name.contains(&slug) || terms.iter().all(|t| name.contains(&t.to_lowercase())) {
            2
        } else if terms.iter().all(|t| desc.contains(&t.to_lowercase())) {
            3
        } else {
            4
        };
        (tier, name.len())
    });
}

fn parse_paru_output(raw: &str) -> Vec<AurPackage> {
    let mut results = Vec::new();
    let mut current: Option<AurPackage> = None;

    for line in raw.lines() {
        if line.starts_with(' ') || line.starts_with('\t') {
            if let Some(ref mut pkg) = current {
                let desc = line.trim();
                if !desc.is_empty() {
                    if !pkg.description.is_empty() {
                        pkg.description.push(' ');
                    }
                    pkg.description.push_str(desc);
                }
            }
            continue;
        }

        if let Some(pkg) = current.take() {
            results.push(pkg);
        }

        let header = line.trim();
        if header.is_empty() {
            continue;
        }

        let mut parts = header.split_whitespace();
        let Some(repo_and_name) = parts.next() else {
            continue;
        };
        let Some((repo, name)) = repo_and_name.split_once('/') else {
            continue;
        };
        let version = parts.next().unwrap_or("").to_string();
        let installed = header.contains("[Installed") || header.contains("[installed");

        current = Some(AurPackage {
            repo: repo.to_string(),
            name: name.to_string(),
            version,
            description: String::new(),
            installed,
        });
    }

    if let Some(pkg) = current {
        results.push(pkg);
    }

    results
}
