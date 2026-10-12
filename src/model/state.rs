use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::ytdlp::{Format, Quality};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum QueueId {
    Main,
    Overnight,
}

impl QueueId {
    pub fn label(self) -> &'static str {
        match self {
            QueueId::Main => "Main",
            QueueId::Overnight => "Overnight",
        }
    }

    pub fn other(self) -> QueueId {
        match self {
            QueueId::Main => QueueId::Overnight,
            QueueId::Overnight => QueueId::Main,
        }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Status {
    Queued,
    Active,
    Paused,
    Done,
    Failed(String),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Item {
    pub id: u64,
    pub parent: Option<u64>,
    pub is_group: bool,
    pub url: String,
    pub title: String,
    pub detail: String,
    pub format: Format,
    pub quality: Quality,
    pub subtitles: bool,
    pub queue: QueueId,
    pub dir: String,
    pub file: Option<String>,
    pub status: Status,
    pub fraction: f32,
    pub downloaded: u64,
    pub total: u64,
    pub added: u64,
    pub finished: Option<u64>,
    pub priority: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub dir: String,
    pub max_active: usize,
    pub limit_on: bool,
    pub limit_mb: u32,
    pub night_from: u32,
    pub night_to: u32,
    pub watch_clipboard: bool,
    pub notifications: bool,
}

impl Default for Settings {
    fn default() -> Self {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        Self {
            dir: format!("{home}/Videos/Downloads"),
            max_active: 3,
            limit_on: false,
            limit_mb: 5,
            night_from: 1,
            night_to: 6,
            watch_clipboard: true,
            notifications: true,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    pub settings: Settings,
    pub items: Vec<Item>,
    pub next_id: u64,
    pub next_priority: i64,
}

pub(crate) fn state_path() -> PathBuf {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("video-downloader").join("state.json")
}

impl State {
    pub fn load() -> Self {
        let mut state: State = std::fs::read_to_string(state_path())
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();

        // Anything that was mid-download when the app closed resumes from its partial file.
        for item in &mut state.items {
            if item.status == Status::Active {
                item.status = Status::Queued;
            }
        }
        state
    }

    pub fn save(&self) {
        let path = state_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let Ok(text) = serde_json::to_string_pretty(self) else {
            return;
        };
        let tmp = path.with_extension("json.tmp");
        if std::fs::write(&tmp, text).is_ok() {
            let _ = std::fs::rename(&tmp, &path);
        }
    }

    pub fn item(&self, id: u64) -> Option<&Item> {
        self.items.iter().find(|i| i.id == id)
    }

    pub fn item_mut(&mut self, id: u64) -> Option<&mut Item> {
        self.items.iter_mut().find(|i| i.id == id)
    }

    pub fn children(&self, id: u64) -> Vec<u64> {
        self.items
            .iter()
            .filter(|i| i.parent == Some(id))
            .map(|i| i.id)
            .collect()
    }
}
