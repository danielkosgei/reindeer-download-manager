use std::process::Command;

use crate::ytdlp::download::{last_line, spawn_error};
use crate::ytdlp::{Entry, Fetched, VideoInfo, tool};

pub fn format_duration(secs: f64) -> String {
    let total = secs.round() as u64;
    let (h, m, s) = (total / 3600, (total % 3600) / 60, total % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

pub(crate) fn format_upload_date(raw: &str) -> String {
    if raw.len() == 8 {
        format!("{}-{}-{}", &raw[0..4], &raw[4..6], &raw[6..8])
    } else {
        raw.to_string()
    }
}

pub(crate) fn video_info(v: &serde_json::Value) -> VideoInfo {
    let title = v["title"].as_str().unwrap_or("Untitled").to_string();
    let uploader = v["uploader"]
        .as_str()
        .or_else(|| v["channel"].as_str())
        .unwrap_or("Unknown channel")
        .to_string();
    let duration = v["duration"]
        .as_f64()
        .map(format_duration)
        .unwrap_or_else(|| "--:--".to_string());

    let max_height = v["formats"]
        .as_array()
        .map(|fs| {
            fs.iter()
                .filter_map(|f| f["height"].as_u64())
                .max()
                .unwrap_or(0)
        })
        .unwrap_or(0);

    let mut parts = Vec::new();
    if let Some(d) = v["upload_date"].as_str() {
        parts.push(format!("Uploaded {}", format_upload_date(d)));
    }
    if max_height > 0 {
        parts.push(format!("up to {max_height}p"));
    }

    VideoInfo {
        title,
        uploader,
        duration,
        meta: parts.join(" · "),
    }
}

/// Blocking: call from a background thread. Works for single videos and playlists.
pub fn fetch(url: &str) -> Result<Fetched, String> {
    let out = Command::new(tool("yt-dlp"))
        .args([
            "--flat-playlist",
            "--dump-single-json",
            "--no-warnings",
            url,
        ])
        .output()
        .map_err(spawn_error)?;

    if !out.status.success() {
        return Err(last_line(&String::from_utf8_lossy(&out.stderr)));
    }

    let v: serde_json::Value = serde_json::from_slice(&out.stdout)
        .map_err(|e| format!("Couldn't read video info: {e}"))?;

    let is_playlist = v["_type"].as_str() == Some("playlist");
    let Some(raw_entries) = v["entries"].as_array().filter(|_| is_playlist) else {
        return Ok(Fetched::Video(video_info(&v)));
    };

    let mut total_secs = 0.0;
    let mut entries = Vec::new();
    for e in raw_entries {
        let Some(link) = e["url"].as_str().or_else(|| e["webpage_url"].as_str()) else {
            continue;
        };
        let secs = e["duration"].as_f64().unwrap_or(0.0);
        total_secs += secs;
        entries.push(Entry {
            url: link.to_string(),
            title: e["title"].as_str().unwrap_or("Untitled").to_string(),
            duration: if secs > 0.0 {
                format_duration(secs)
            } else {
                String::new()
            },
        });
    }

    if entries.is_empty() {
        return Err("This playlist has no videos you can download".to_string());
    }

    Ok(Fetched::Playlist {
        title: v["title"].as_str().unwrap_or("Playlist").to_string(),
        uploader: v["uploader"]
            .as_str()
            .or_else(|| v["channel"].as_str())
            .unwrap_or("Unknown channel")
            .to_string(),
        total: if total_secs > 0.0 {
            format_duration(total_secs)
        } else {
            String::new()
        },
        entries,
    })
}

pub(crate) fn parse_num(s: &str) -> Option<f64> {
    s.trim().parse::<f64>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_duration_drops_hours_when_zero() {
        assert_eq!(format_duration(0.0), "0:00");
        assert_eq!(format_duration(65.4), "1:05");
    }

    #[test]
    fn format_duration_includes_hours() {
        assert_eq!(format_duration(3725.0), "1:02:05");
    }
}
