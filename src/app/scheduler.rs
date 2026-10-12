use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use chrono::Timelike;
use gpui::Context;

use crate::app::{Downloader, Run, looks_like_url};
use crate::model::{QueueId, Status, free_space, notify, now};
use crate::ytdlp;
use crate::ytdlp::{DownloadOptions, Event};

impl Downloader {
    pub fn overnight_open(&self) -> bool {
        let hour = chrono::Local::now().hour();
        let (from, to) = (self.state.settings.night_from, self.state.settings.night_to);
        if from == to {
            true
        } else if from < to {
            hour >= from && hour < to
        } else {
            hour >= from || hour < to
        }
    }

    pub(crate) fn tick(&mut self, cx: &mut Context<Self>) {
        self.ticks += 1;
        let mut changed = false;

        // Clipboard watching: offer to add copied video links.
        if let Some(text) = cx.read_from_clipboard().and_then(|i| i.text()) {
            let text = text.trim().to_string();
            if self.ticks == 1 {
                self.last_clip = text;
            } else if text != self.last_clip {
                self.last_clip = text.clone();
                if self.state.settings.watch_clipboard
                    && looks_like_url(&text)
                    && self.add_window.is_none()
                    && !self.state.items.iter().any(|i| i.url == text)
                {
                    self.banner = Some(text);
                    changed = true;
                }
            }
        }

        // Pause overnight downloads that are still running after the window closes.
        if !self.overnight_open() {
            let running: Vec<u64> = self
                .state
                .items
                .iter()
                .filter(|i| {
                    !i.is_group && i.status == Status::Active && i.queue == QueueId::Overnight
                })
                .map(|i| i.id)
                .collect();
            for id in running {
                if let Some(run) = self.runs.remove(&id) {
                    run.stop.store(true, Ordering::Relaxed);
                }
                if let Some(item) = self.state.item_mut(id) {
                    item.status = Status::Queued;
                }
                self.dirty = true;
                changed = true;
            }
        }

        self.start_ready(cx);

        if self.dirty && self.ticks.is_multiple_of(2) {
            self.state.save();
            self.dirty = false;
        }
        if changed {
            cx.notify();
        }
    }

    pub(crate) fn start_ready(&mut self, cx: &mut Context<Self>) {
        let max = self.state.settings.max_active.max(1);
        let active = self.active_count();
        if active >= max {
            return;
        }
        let open = self.overnight_open();
        let mut ready: Vec<(i64, u64)> = self
            .state
            .items
            .iter()
            .filter(|i| {
                !i.is_group && i.status == Status::Queued && (i.queue == QueueId::Main || open)
            })
            .map(|i| (i.priority, i.id))
            .collect();
        ready.sort();
        let free = max.saturating_sub(active);
        for (_, id) in ready.into_iter().take(free) {
            self.start_item(id, cx);
        }
    }

    pub(crate) fn start_item(&mut self, id: u64, cx: &mut Context<Self>) {
        let settings = self.state.settings.clone();
        let Some(item) = self.state.item_mut(id) else {
            return;
        };
        if item.status == Status::Active {
            return;
        }
        item.status = Status::Active;

        let limit_kbps = if settings.limit_on {
            Some(((settings.limit_mb * 1024) / settings.max_active.max(1) as u32).max(32))
        } else {
            None
        };
        let opts = DownloadOptions {
            url: item.url.clone(),
            format: item.format,
            quality: item.quality,
            subtitles: item.subtitles,
            dir: item.dir.clone(),
            limit_kbps,
        };

        let stop = Arc::new(AtomicBool::new(false));
        self.runs.insert(
            id,
            Run {
                stop: stop.clone(),
                speed: 0.0,
                eta: None,
                samples: VecDeque::new(),
            },
        );

        let (tx, rx) = async_channel::unbounded();
        std::thread::spawn(move || {
            ytdlp::download(opts, stop, |ev| {
                let _ = tx.send_blocking(ev);
            });
        });

        cx.spawn(async move |this, cx| {
            while let Ok(ev) = rx.recv().await {
                let alive = this
                    .update(cx, |this, cx| {
                        this.apply_event(id, ev);
                        cx.notify();
                    })
                    .is_ok();
                if !alive {
                    break;
                }
            }
        })
        .detach();

        self.dirty = true;
        cx.notify();
    }

    pub(crate) fn apply_event(&mut self, id: u64, ev: Event) {
        let mut finished = false;
        {
            let Some(item) = self.state.items.iter_mut().find(|i| i.id == id) else {
                return;
            };
            if item.status != Status::Active {
                return;
            }
            match ev {
                Event::Progress {
                    fraction,
                    downloaded,
                    total,
                    speed,
                    eta,
                } => {
                    item.fraction = fraction;
                    item.downloaded = downloaded;
                    item.total = total;
                    if let Some(run) = self.runs.get_mut(&id) {
                        run.speed = speed;
                        run.eta = eta;
                        run.samples.push_back(speed as f32);
                        if run.samples.len() > 40 {
                            run.samples.pop_front();
                        }
                    }
                }
                Event::Path(path) => item.file = Some(path),
                Event::Done => {
                    item.status = Status::Done;
                    item.fraction = 1.0;
                    item.finished = Some(now());
                    if let Some(file) = item.file.clone() {
                        if let Ok(meta) = std::fs::metadata(&file) {
                            item.total = meta.len();
                            item.downloaded = meta.len();
                        }
                        if item.title == item.url
                            && let Some(stem) = std::path::Path::new(&file).file_stem()
                        {
                            item.title = stem.to_string_lossy().to_string();
                        }
                    }
                    finished = true;
                }
                Event::Failed(e) => item.status = Status::Failed(e),
                Event::Stopped => {}
            }
        }

        if finished
            || matches!(
                self.state.item(id).map(|i| &i.status),
                Some(Status::Failed(_))
            )
        {
            self.runs.remove(&id);
        }
        if finished {
            self.free_space = free_space(&self.state.settings.dir);
            self.notify_finished(id);
        }
        if matches!(
            self.state.item(id).map(|i| &i.status),
            Some(Status::Failed(_))
        ) {
            self.notify_failed(id);
        }
        self.dirty = true;
    }

    /// A standalone download finished, or the last video of a playlist did.
    /// Individual playlist videos stay quiet so a long playlist doesn't flood the
    /// desktop.
    fn notify_finished(&self, id: u64) {
        if !self.state.settings.notifications {
            return;
        }
        let Some(item) = self.state.item(id) else {
            return;
        };
        match item.parent {
            None => notify("Download complete", &item.title),
            Some(group_id) => {
                let videos = self.state.children(group_id);
                let all_done = videos.iter().all(|v| {
                    self.state
                        .item(*v)
                        .is_some_and(|i| i.status == Status::Done)
                });
                if let Some(group) = self.state.item(group_id).filter(|_| all_done) {
                    let body = format!("{} ({} videos)", group.title, videos.len());
                    notify("Playlist complete", &body);
                }
            }
        }
    }

    /// Only standalone failures are announced; a failed playlist video shows in the
    /// list and its group, like its siblings, is not interrupted.
    fn notify_failed(&self, id: u64) {
        if !self.state.settings.notifications {
            return;
        }
        let Some(item) = self.state.item(id) else {
            return;
        };
        if let (None, Status::Failed(error)) = (item.parent, &item.status) {
            notify("Download failed", &format!("{}: {}", item.title, error));
        }
    }
}
