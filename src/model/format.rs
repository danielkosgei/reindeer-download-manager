pub fn format_when(ts: u64) -> String {
    use chrono::{DateTime, Local, Utc};
    DateTime::<Utc>::from_timestamp(ts as i64, 0)
        .map(|d| {
            d.with_timezone(&Local)
                .format("%b %-d at %H:%M")
                .to_string()
        })
        .unwrap_or_default()
}

pub fn hour_label(h: u32) -> String {
    let (n, suffix) = match h % 24 {
        0 => (12, "AM"),
        x if x < 12 => (x, "AM"),
        12 => (12, "PM"),
        x => (x - 12, "PM"),
    };
    format!("{n}:00 {suffix}")
}

pub fn human_bytes(b: u64) -> String {
    if b == 0 {
        return "–".to_string();
    }
    let b = b as f64;
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    if b >= GB {
        format!("{:.1} GB", b / GB)
    } else if b >= MB {
        format!("{:.0} MB", b / MB)
    } else {
        format!("{:.0} KB", b / KB)
    }
}

pub fn human_speed(bytes_per_sec: f64) -> String {
    if bytes_per_sec <= 0.0 {
        "–".to_string()
    } else {
        format!("{:.1} MB/s", bytes_per_sec / (1024.0 * 1024.0))
    }
}

pub fn human_eta(secs: Option<u64>) -> String {
    match secs {
        None => "–".to_string(),
        Some(s) if s < 60 => format!("{s}s"),
        Some(s) if s < 3600 => format!("{}m", s / 60),
        Some(s) => format!("{}h {}m", s / 3600, (s % 3600) / 60),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hour_label_uses_12_hour_clock() {
        assert_eq!(hour_label(0), "12:00 AM");
        assert_eq!(hour_label(12), "12:00 PM");
        assert_eq!(hour_label(13), "1:00 PM");
        assert_eq!(hour_label(23), "11:00 PM");
        assert_eq!(hour_label(24), "12:00 AM");
    }

    #[test]
    fn human_bytes_picks_a_unit() {
        assert_eq!(human_bytes(0), "–");
        assert_eq!(human_bytes(512 * 1024), "512 KB");
        assert_eq!(human_bytes(2 * 1024 * 1024), "2 MB");
        assert_eq!(
            human_bytes(5 * 1024 * 1024 * 1024 + 512 * 1024 * 1024),
            "5.5 GB"
        );
    }

    #[test]
    fn human_speed_reports_mb_per_second() {
        assert_eq!(human_speed(0.0), "–");
        assert_eq!(human_speed(2.0 * 1024.0 * 1024.0), "2.0 MB/s");
    }

    #[test]
    fn human_eta_scales_units() {
        assert_eq!(human_eta(None), "–");
        assert_eq!(human_eta(Some(45)), "45s");
        assert_eq!(human_eta(Some(125)), "2m");
        assert_eq!(human_eta(Some(3725)), "1h 2m");
    }
}
