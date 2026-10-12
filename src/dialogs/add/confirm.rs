use gpui::Context;

use crate::app::Downloader;
use crate::dialogs::add::Found;
use crate::model::{Item, QueueId, Status, now, sanitize};
use crate::ytdlp::{Format, Quality};

pub(crate) struct Spec {
    url: String,
    title: String,
    detail: String,
}

impl Downloader {
    pub fn add_confirm(&mut self, cx: &mut Context<Self>) {
        let Some(add) = self.add.as_mut() else {
            return;
        };
        let Some(found) = add.found.as_ref() else {
            add.error = Some("Paste a link first".to_string());
            cx.notify();
            return;
        };

        let format = Format::ALL[add.format_ix];
        let quality = Quality::ALL[add.quality_ix];
        let queue = add.queue;
        let status = if add.paused {
            Status::Paused
        } else {
            Status::Queued
        };
        let mut dir = add.dir.clone();
        let mut group: Option<Spec> = None;
        let mut specs: Vec<Spec> = Vec::new();

        match found {
            Found::Video { info, url } => specs.push(Spec {
                url: url.clone(),
                title: info.title.clone(),
                detail: format!("{} · {}", info.uploader, info.duration),
            }),
            Found::Playlist {
                url,
                title,
                uploader,
                entries,
                checked,
                ..
            } => {
                group = Some(Spec {
                    url: url.clone(),
                    title: title.clone(),
                    detail: uploader.clone(),
                });
                dir = format!("{}/{}", dir.trim_end_matches('/'), sanitize(title));
                for (entry, on) in entries.iter().zip(checked) {
                    if *on {
                        specs.push(Spec {
                            url: entry.url.clone(),
                            title: entry.title.clone(),
                            detail: entry.duration.clone(),
                        });
                    }
                }
            }
            Found::Batch(links) => {
                for link in links {
                    specs.push(Spec {
                        url: link.clone(),
                        title: link.clone(),
                        detail: String::new(),
                    });
                }
            }
        }

        if specs.is_empty() {
            add.error = Some("Select at least one video".to_string());
            cx.notify();
            return;
        }

        let subtitles = false;
        let mut first_id = None;
        let parent = group.map(|g| {
            let id = self.new_item(
                g,
                None,
                true,
                format,
                quality,
                subtitles,
                queue,
                &dir,
                Status::Queued,
            );
            first_id = Some(id);
            id
        });
        for spec in specs {
            let id = self.new_item(
                spec,
                parent,
                false,
                format,
                quality,
                subtitles,
                queue,
                &dir,
                status.clone(),
            );
            if first_id.is_none() {
                first_id = Some(id);
            }
        }

        if let Some(id) = parent {
            self.expanded.insert(id);
        }
        self.selected = first_id;
        self.close_add(cx);
        self.dirty = true;
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new_item(
        &mut self,
        spec: Spec,
        parent: Option<u64>,
        is_group: bool,
        format: Format,
        quality: Quality,
        subtitles: bool,
        queue: QueueId,
        dir: &str,
        status: Status,
    ) -> u64 {
        let id = self.state.next_id;
        self.state.next_id += 1;
        let priority = self.state.next_priority;
        self.state.next_priority += 1;
        self.state.items.push(Item {
            id,
            parent,
            is_group,
            url: spec.url,
            title: spec.title,
            detail: spec.detail,
            format,
            quality,
            subtitles,
            queue,
            dir: dir.to_string(),
            file: None,
            status,
            fraction: 0.0,
            downloaded: 0,
            total: 0,
            added: now(),
            finished: None,
            priority,
        });
        id
    }
}
