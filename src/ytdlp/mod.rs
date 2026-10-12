mod download;
mod fetch;

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub use download::download;
pub use fetch::fetch;

/// The folder holding the reindeer executable. Release packages ship yt-dlp and
/// ffmpeg here.
fn bundled_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()?
        .parent()
        .map(Path::to_path_buf)
}

/// The program to run for `name`: the copy bundled next to reindeer if there is
/// one, otherwise the bare name, which resolves through `PATH` (source builds).
pub(crate) fn tool(name: &str) -> OsString {
    bundled_dir()
        .map(|dir| dir.join(name))
        .filter(|path| path.is_file())
        .map_or_else(|| OsString::from(name), PathBuf::into_os_string)
}

/// Where yt-dlp should look for ffmpeg, when ffmpeg is bundled.
pub(crate) fn bundled_ffmpeg_dir() -> Option<PathBuf> {
    bundled_dir().filter(|dir| dir.join("ffmpeg").is_file())
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Format {
    Mp4,
    Mkv,
    Mp3,
}

impl Format {
    pub const ALL: [Format; 3] = [Format::Mp4, Format::Mkv, Format::Mp3];

    pub fn label(self) -> &'static str {
        match self {
            Format::Mp4 => "MP4 video",
            Format::Mkv => "MKV video",
            Format::Mp3 => "MP3 audio",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            Format::Mp4 => "MP4",
            Format::Mkv => "MKV",
            Format::Mp3 => "MP3",
        }
    }

    pub fn is_audio(self) -> bool {
        self == Format::Mp3
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Quality {
    P1080,
    P720,
    P480,
    Best,
}

impl Quality {
    pub const ALL: [Quality; 4] = [Quality::P1080, Quality::P720, Quality::P480, Quality::Best];

    pub fn label(self) -> &'static str {
        match self {
            Quality::P1080 => "1080p",
            Quality::P720 => "720p",
            Quality::P480 => "480p",
            Quality::Best => "Best available",
        }
    }

    fn max_height(self) -> Option<u32> {
        match self {
            Quality::P1080 => Some(1080),
            Quality::P720 => Some(720),
            Quality::P480 => Some(480),
            Quality::Best => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct VideoInfo {
    pub title: String,
    pub uploader: String,
    pub duration: String,
    pub meta: String,
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub url: String,
    pub title: String,
    pub duration: String,
}

#[derive(Clone, Debug)]
pub enum Fetched {
    Video(VideoInfo),
    Playlist {
        title: String,
        uploader: String,
        total: String,
        entries: Vec<Entry>,
    },
}

#[derive(Clone, Debug)]
pub struct DownloadOptions {
    pub url: String,
    pub format: Format,
    pub quality: Quality,
    pub subtitles: bool,
    pub dir: String,
    pub limit_kbps: Option<u32>,
}

#[derive(Debug)]
pub enum Event {
    Progress {
        fraction: f32,
        downloaded: u64,
        total: u64,
        speed: f64,
        eta: Option<u64>,
    },
    Path(String),
    Done,
    Failed(String),
    Stopped,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool_falls_back_to_the_bare_name_when_not_bundled() {
        assert_eq!(
            tool("reindeer-not-a-real-tool"),
            OsString::from("reindeer-not-a-real-tool")
        );
    }
}
