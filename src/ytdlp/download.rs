use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::ytdlp::fetch::parse_num;
use crate::ytdlp::{DownloadOptions, Event, Format, bundled_ffmpeg_dir, tool};

pub(crate) fn spawn_error(e: std::io::Error) -> String {
    if e.kind() == std::io::ErrorKind::NotFound {
        "yt-dlp not found. Install it with: sudo pacman -S yt-dlp ffmpeg".to_string()
    } else {
        e.to_string()
    }
}

pub(crate) fn last_line(text: &str) -> String {
    text.lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("yt-dlp failed")
        .trim()
        .trim_start_matches("ERROR: ")
        .to_string()
}

pub(crate) fn path_from_line(line: &str) -> Option<String> {
    if let Some(rest) = line.strip_prefix("[Merger] Merging formats into \"") {
        return Some(rest.trim_end_matches('"').to_string());
    }
    if let Some(rest) = line.strip_prefix("[ExtractAudio] Destination: ") {
        return Some(rest.trim().to_string());
    }
    if let Some(rest) = line.strip_prefix("[download] Destination: ") {
        return Some(rest.trim().to_string());
    }
    if let Some(rest) = line.strip_prefix("[download] ")
        && let Some(path) = rest.strip_suffix(" has already been downloaded")
    {
        return Some(path.trim().to_string());
    }
    None
}

/// Blocking: call from a background thread. Set `stop` to pause or cancel.
pub fn download(opts: DownloadOptions, stop: Arc<AtomicBool>, emit: impl Fn(Event)) {
    let _ = std::fs::create_dir_all(&opts.dir);

    let mut cmd = Command::new(tool("yt-dlp"));
    cmd.args(["--no-playlist", "--newline", "--no-colors", "--continue"]);
    if let Some(dir) = bundled_ffmpeg_dir() {
        cmd.arg("--ffmpeg-location").arg(dir);
    }
    cmd.args([
        "--progress-template",
        "download:PROG|%(progress.downloaded_bytes)s|%(progress.total_bytes)s|%(progress.total_bytes_estimate)s|%(progress.speed)s|%(progress.eta)s",
    ]);
    cmd.args([
        "-o",
        &format!("{}/%(title).150B.%(ext)s", opts.dir.trim_end_matches('/')),
    ]);

    if let Some(kbps) = opts.limit_kbps {
        cmd.args(["--limit-rate", &format!("{kbps}K")]);
    }

    if opts.format.is_audio() {
        cmd.args(["-f", "ba/b", "-x", "--audio-format", "mp3"]);
    } else {
        let selector = match opts.quality.max_height() {
            Some(h) => format!("bv*[height<={h}]+ba/b[height<={h}]/b"),
            None => "bv*+ba/b".to_string(),
        };
        cmd.args(["-f", &selector]);
        let container = if opts.format == Format::Mkv {
            "mkv"
        } else {
            "mp4"
        };
        cmd.args(["--merge-output-format", container]);
        if opts.subtitles {
            cmd.args(["--write-subs", "--sub-langs", "en.*"]);
        }
    }

    cmd.arg(&opts.url);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            emit(Event::Failed(spawn_error(e)));
            return;
        }
    };

    // Drain stderr on its own thread so the pipe never fills up.
    let stderr = child.stderr.take();
    let stderr_thread = std::thread::spawn(move || {
        let mut text = String::new();
        if let Some(mut s) = stderr {
            let _ = std::io::Read::read_to_string(&mut s, &mut text);
        }
        text
    });

    // Video downloads fetch video and audio as separate streams, so the byte
    // counter resets once. Spread overall progress across the stages.
    let expected_stages: f32 = if opts.format.is_audio() { 1.0 } else { 2.0 };
    let mut stage: f32 = 0.0;
    let mut last_downloaded: f64 = 0.0;
    let mut prior_bytes: f64 = 0.0;

    if let Some(stdout) = child.stdout.take() {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if stop.load(Ordering::Relaxed) {
                let _ = child.kill();
                let _ = child.wait();
                emit(Event::Stopped);
                return;
            }

            if let Some(path) = path_from_line(&line) {
                emit(Event::Path(path));
                continue;
            }

            let Some(rest) = line.strip_prefix("PROG|") else {
                continue;
            };
            let f: Vec<&str> = rest.split('|').collect();
            if f.len() < 5 {
                continue;
            }

            let downloaded = parse_num(f[0]).unwrap_or(0.0);
            let total = parse_num(f[1]).or_else(|| parse_num(f[2]));
            let speed = parse_num(f[3]).unwrap_or(0.0);
            let eta = parse_num(f[4]).map(|e| e as u64);

            if downloaded + 1.0 < last_downloaded {
                stage += 1.0;
                prior_bytes += last_downloaded;
            }
            last_downloaded = downloaded;

            let frac_in_stage = total
                .filter(|t| *t > 0.0)
                .map(|t| (downloaded / t) as f32)
                .unwrap_or(0.0)
                .clamp(0.0, 1.0);
            let fraction = ((stage + frac_in_stage) / expected_stages).clamp(0.0, 0.99);

            emit(Event::Progress {
                fraction,
                downloaded: (prior_bytes + downloaded) as u64,
                total: (prior_bytes + total.unwrap_or(downloaded)) as u64,
                speed,
                eta,
            });
        }
    }

    let status = child.wait();
    let stderr_text = stderr_thread.join().unwrap_or_default();

    if stop.load(Ordering::Relaxed) {
        emit(Event::Stopped);
        return;
    }

    match status {
        Ok(s) if s.success() => emit(Event::Done),
        Ok(_) => emit(Event::Failed(last_line(&stderr_text))),
        Err(e) => emit(Event::Failed(e.to_string())),
    }
}
