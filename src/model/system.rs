use std::time::{SystemTime, UNIX_EPOCH};

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn free_space(dir: &str) -> String {
    let mut path = std::path::Path::new(dir);
    while !path.exists() {
        match path.parent() {
            Some(parent) => path = parent,
            None => break,
        }
    }
    let out = std::process::Command::new("df")
        .args(["--output=avail", "-B1"])
        .arg(path)
        .output();
    let Ok(out) = out else {
        return String::new();
    };
    let text = String::from_utf8_lossy(&out.stdout);
    match text
        .lines()
        .nth(1)
        .and_then(|l| l.trim().parse::<u64>().ok())
    {
        Some(bytes) => format!("Free space {} GB", bytes / 1_000_000_000),
        None => String::new(),
    }
}

pub fn open_path(path: &str) {
    let _ = std::process::Command::new("xdg-open").arg(path).spawn();
}

/// Shows a desktop notification via `notify-send`. Runs on a thread so the UI
/// never waits on it, and a missing `notify-send` is silently ignored.
pub fn notify(summary: &str, body: &str) {
    let (summary, body) = (summary.to_string(), body.to_string());
    std::thread::spawn(move || {
        let _ = std::process::Command::new("notify-send")
            .args(["--app-name=Reindeer", "--", &summary, &body])
            .status();
    });
}

pub fn sanitize(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| if "/\\:*?\"<>|".contains(c) { '-' } else { c })
        .collect();
    let cleaned = cleaned.trim().trim_matches('.').to_string();
    if cleaned.is_empty() {
        "Playlist".to_string()
    } else {
        cleaned.chars().take(80).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_replaces_path_separators() {
        assert_eq!(sanitize("a/b:c"), "a-b-c");
    }

    #[test]
    fn sanitize_trims_whitespace_and_dots() {
        assert_eq!(sanitize("  ..x..  "), "x");
    }

    #[test]
    fn sanitize_falls_back_when_empty() {
        assert_eq!(sanitize("   "), "Playlist");
    }

    #[test]
    fn sanitize_caps_length_at_80_chars() {
        assert_eq!(sanitize(&"a".repeat(100)).chars().count(), 80);
    }
}
