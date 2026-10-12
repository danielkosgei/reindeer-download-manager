pub mod confirm;
pub mod fetch;
pub mod view;

use gpui::{App, Context, Entity, prelude::*};

use crate::app::{Downloader, looks_like_url};
use crate::dialogs::{DialogKind, DialogView};
use crate::model::QueueId;
use crate::ui::text_field::{TextEvent, TextField};
use crate::ytdlp::{Entry, VideoInfo};

pub enum Found {
    Video {
        info: VideoInfo,
        url: String,
    },
    Playlist {
        url: String,
        title: String,
        uploader: String,
        total: String,
        entries: Vec<Entry>,
        checked: Vec<bool>,
        already: Vec<bool>,
    },
    Batch(Vec<String>),
}

pub struct AddDialog {
    pub url: Entity<TextField>,
    pub fetching: bool,
    pub generation: u64,
    pub found: Option<Found>,
    pub error: Option<String>,
    pub format_ix: usize,
    pub quality_ix: usize,
    pub queue: QueueId,
    pub paused: bool,
    pub dir: String,
}

/// The clipboard text, if it is a single web link.
fn clipboard_link(cx: &App) -> Option<String> {
    let text = cx.read_from_clipboard()?.text()?;
    let text = text.trim();
    looks_like_url(text).then(|| text.to_string())
}

impl Downloader {
    pub fn open_add(&mut self, prefill: Option<String>, cx: &mut Context<Self>) {
        if let Some(handle) = self.add_window {
            let _ = handle.update(cx, |_, window, _| window.activate_window());
            if let Some(text) = prefill
                && let Some(field) = self.add.as_ref().map(|a| a.url.clone())
            {
                field.update(cx, |f, cx| f.set_text(text, cx));
                self.add_fetch(cx);
            }
            return;
        }

        // Opening from the toolbar picks up a link already on the clipboard.
        let prefill = prefill.or_else(|| clipboard_link(cx));
        let field = cx.new(|cx| {
            TextField::new(
                cx,
                "Paste a video or playlist link, or several links",
                Some("link"),
                true,
            )
        });
        cx.subscribe(&field, |this, _field, ev: &TextEvent, cx| match ev {
            TextEvent::Changed => {
                if let Some(add) = this.add.as_mut() {
                    add.generation += 1;
                    add.fetching = false;
                    add.found = None;
                    add.error = None;
                    cx.notify();
                }
            }
            TextEvent::Pasted | TextEvent::Submit => this.add_fetch(cx),
            TextEvent::Cancel => this.close_add(cx),
        })
        .detach();
        cx.observe(&field, |_, _, cx| cx.notify()).detach();

        self.add = Some(AddDialog {
            url: field.clone(),
            fetching: false,
            generation: 0,
            found: None,
            error: None,
            format_ix: 0,
            quality_ix: 0,
            queue: QueueId::Main,
            paused: false,
            dir: self.state.settings.dir.clone(),
        });
        self.banner = None;
        self.open_picker = None;

        if let Some(text) = prefill {
            field.update(cx, |f, cx| f.set_text(text, cx));
        }
        let has_text = !field.read(cx).text().is_empty();

        // Deferred: opening a window draws it right away, and that draw reads this
        // entity, which is still being updated by the click that triggered us.
        let app = cx.entity();
        let options = crate::dialogs::dialog_options("Add download", 580., 640., cx);
        let field_for_window = field.clone();
        let app_for_window = app.clone();
        cx.defer(move |cx| {
            let handle = cx.open_window(options, move |window, cx| {
                let view = cx.new(|cx| DialogView::new(app_for_window, DialogKind::Add, cx));
                let focus = view.read(cx).focus.clone();
                window.focus(&focus, cx);
                field_for_window.update(cx, |f, cx| f.focus(window, cx));
                view
            });
            if let Ok(handle) = handle {
                app.update(cx, |this, _| this.add_window = Some(handle.into()));
            }
        });

        if has_text {
            self.add_fetch(cx);
        }
        cx.notify();
    }

    pub fn close_add(&mut self, cx: &mut Context<Self>) {
        self.open_picker = None;
        self.add = None;
        let handle = self.add_window.take();
        self.close_dialog(handle, cx);
        cx.notify();
    }
}
