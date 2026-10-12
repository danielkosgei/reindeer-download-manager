use gpui::Context;

use crate::app::Downloader;
use crate::dialogs::add::Found;
use crate::model::Status;
use crate::ytdlp;
use crate::ytdlp::Fetched;

impl Downloader {
    pub fn add_paste(&mut self, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|i| i.text()) else {
            return;
        };
        if let Some(add) = &self.add {
            add.url
                .update(cx, |f, cx| f.set_text(text.trim().to_string(), cx));
        }
        self.add_fetch(cx);
    }

    pub fn add_fetch(&mut self, cx: &mut Context<Self>) {
        let Some(add) = self.add.as_mut() else {
            return;
        };
        let text = add.url.read(cx).text().to_string();
        let links: Vec<String> = text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(String::from)
            .collect();
        if links.is_empty() {
            return;
        }

        add.generation += 1;
        let generation = add.generation;
        add.error = None;
        add.found = None;

        if links.len() > 1 {
            add.fetching = false;
            add.found = Some(Found::Batch(links));
            cx.notify();
            return;
        }

        add.fetching = true;
        cx.notify();

        let url = links[0].clone();
        let worker_url = url.clone();
        let (tx, rx) = async_channel::bounded(1);
        std::thread::spawn(move || {
            let _ = tx.send_blocking(ytdlp::fetch(&worker_url));
        });

        cx.spawn(async move |this, cx| {
            let Ok(result) = rx.recv().await else {
                return;
            };
            this.update(cx, |this, cx| this.add_fetched(generation, url, result, cx))
                .ok();
        })
        .detach();
    }

    pub(crate) fn add_fetched(
        &mut self,
        generation: u64,
        url: String,
        result: Result<Fetched, String>,
        cx: &mut Context<Self>,
    ) {
        let Some(add) = self.add.as_mut() else {
            return;
        };
        if add.generation != generation {
            return;
        }
        add.fetching = false;
        match result {
            Err(e) => add.error = Some(e),
            Ok(Fetched::Video(info)) => add.found = Some(Found::Video { info, url }),
            Ok(Fetched::Playlist {
                title,
                uploader,
                total,
                entries,
            }) => {
                let already: Vec<bool> = entries
                    .iter()
                    .map(|e| {
                        self.state
                            .items
                            .iter()
                            .any(|i| i.url == e.url && i.status == Status::Done)
                    })
                    .collect();
                let checked = already.iter().map(|a| !a).collect();
                add.found = Some(Found::Playlist {
                    url,
                    title,
                    uploader,
                    total,
                    entries,
                    checked,
                    already,
                });
            }
        }
        cx.notify();
    }

    pub(crate) fn add_count(&self) -> usize {
        match self.add.as_ref().and_then(|a| a.found.as_ref()) {
            Some(Found::Video { .. }) => 1,
            Some(Found::Playlist { checked, .. }) => checked.iter().filter(|c| **c).count(),
            Some(Found::Batch(links)) => links.len(),
            None => 0,
        }
    }
}
