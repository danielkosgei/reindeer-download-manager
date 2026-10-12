use gpui::{Context, Div, div, prelude::*};

use crate::app::Downloader;
use crate::model::human_speed;
use crate::ui::icon;
use crate::ui::theme::Theme;

impl Downloader {
    pub fn render_status_bar(&self, t: Theme, cx: &mut Context<Self>) -> Div {
        let active = self.active_count();
        let left = if active > 0 {
            format!("{active} downloading · {}", human_speed(self.total_speed()))
        } else {
            "Ready".to_string()
        };
        let s = &self.state.settings;
        let limit = if s.limit_on {
            format!("Limit {} MB/s", s.limit_mb)
        } else {
            "Limit off".to_string()
        };

        div()
            .flex()
            .justify_between()
            .items_center()
            .px_4()
            .py_2()
            .border_t(t.hair)
            .border_color(t.border)
            .text_xs()
            .text_color(t.text_2)
            .child(left)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_4()
                    .child(
                        div()
                            .id("watch-status")
                            .flex()
                            .items_center()
                            .gap_1()
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.settings.watch_clipboard =
                                    !this.state.settings.watch_clipboard;
                                this.dirty = true;
                                cx.notify();
                            }))
                            .child(icon("clipboard", 14., t.text_2))
                            .child(if s.watch_clipboard {
                                "Watching clipboard"
                            } else {
                                "Clipboard off"
                            }),
                    )
                    .child(limit)
                    .child(self.free_space.clone()),
            )
    }
}
