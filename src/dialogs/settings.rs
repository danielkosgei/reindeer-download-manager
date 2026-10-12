use gpui::{AnyElement, Context, FontWeight, PathPromptOptions, div, prelude::*, px};

use crate::app::{Downloader, PickerId};
use crate::model::hour_label;
use crate::ui::theme::Theme;
use crate::ui::{button, icon, option_row, picker, primary_button, text_link, toggle};

impl Downloader {
    pub fn render_settings(&self, t: Theme, cx: &mut Context<Self>) -> AnyElement {
        let s = &self.state.settings;
        let open = self.open_picker;

        let panel = div()
            .w(px(460.))
            .p_5()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div().flex().justify_between().items_center().child(
                    div()
                        .text_base()
                        .font_weight(FontWeight::MEDIUM)
                        .child("Settings"),
                ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().text_xs().text_color(t.text_2).child("Default folder"))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .h(px(36.))
                            .px_3()
                            .rounded_lg()
                            .border(t.hair)
                            .border_color(t.border)
                            .text_sm()
                            .text_color(t.text_2)
                            .child(icon("folder", 16., t.text_2))
                            .child(div().flex_1().min_w_0().truncate().child(s.dir.clone()))
                            .child(text_link(t, "settings-change-dir", "Change").on_click(
                                cx.listener(|_, _, _, cx| {
                                    let rx = cx.prompt_for_paths(PathPromptOptions {
                                        files: false,
                                        directories: true,
                                        multiple: false,
                                        prompt: None,
                                    });
                                    cx.spawn(async move |this, cx| {
                                        if let Ok(Ok(Some(paths))) = rx.await
                                            && let Some(path) = paths.first()
                                        {
                                            let dir = path.to_string_lossy().to_string();
                                            this.update(cx, |this, cx| {
                                                this.state.settings.dir = dir;
                                                this.free_space = crate::model::free_space(
                                                    &this.state.settings.dir,
                                                );
                                                this.dirty = true;
                                                cx.notify();
                                            })
                                            .ok();
                                        }
                                    })
                                    .detach();
                                }),
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_xs()
                            .text_color(t.text_2)
                            .child("Overnight queue only downloads between"),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_3()
                            .child(picker(
                                t,
                                "night-from",
                                "From",
                                hour_label(s.night_from),
                                open == Some(PickerId::NightFrom),
                                cx.listener(|this, _, _, cx| {
                                    this.toggle_picker(PickerId::NightFrom, cx)
                                }),
                                (0..24)
                                    .map(|hour| {
                                        option_row(
                                            t,
                                            ("night-from-option", hour),
                                            hour_label(hour),
                                            hour == s.night_from,
                                            cx.listener(move |this, _, _, cx| {
                                                this.state.settings.night_from = hour;
                                                this.open_picker = None;
                                                this.dirty = true;
                                                cx.notify();
                                            }),
                                        )
                                    })
                                    .collect(),
                            ))
                            .child(picker(
                                t,
                                "night-to",
                                "Until",
                                hour_label(s.night_to),
                                open == Some(PickerId::NightTo),
                                cx.listener(|this, _, _, cx| {
                                    this.toggle_picker(PickerId::NightTo, cx)
                                }),
                                (0..24)
                                    .map(|hour| {
                                        option_row(
                                            t,
                                            ("night-to-option", hour),
                                            hour_label(hour),
                                            hour == s.night_to,
                                            cx.listener(move |this, _, _, cx| {
                                                this.state.settings.night_to = hour;
                                                this.open_picker = None;
                                                this.dirty = true;
                                                cx.notify();
                                            }),
                                        )
                                    })
                                    .collect(),
                            )),
                    ),
            )
            .child(
                div()
                    .id("watch-toggle")
                    .flex()
                    .items_center()
                    .justify_between()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.settings.watch_clipboard = !this.state.settings.watch_clipboard;
                        this.dirty = true;
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(div().text_sm().child("Watch clipboard for links"))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(t.muted)
                                    .child("Offers to add video links you copy."),
                            ),
                    )
                    .child(toggle(t, s.watch_clipboard)),
            )
            .child(
                div()
                    .id("notify-toggle")
                    .flex()
                    .items_center()
                    .justify_between()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.settings.notifications = !this.state.settings.notifications;
                        this.dirty = true;
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(div().text_sm().child("Desktop notifications"))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(t.muted)
                                    .child("When a download or playlist finishes or fails."),
                            ),
                    )
                    .child(toggle(t, s.notifications)),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .border_t(t.hair)
                    .border_color(t.border)
                    .pt_4()
                    .child(
                        button(t, "settings-reveal", "folder-open", "Open data folder").on_click(
                            cx.listener(|_, _, _, _| {
                                if let Some(home) = std::env::var_os("HOME") {
                                    let path = std::path::Path::new(&home)
                                        .join(".local/share/video-downloader");
                                    crate::model::open_path(&path.to_string_lossy());
                                }
                            }),
                        ),
                    )
                    .child(
                        primary_button(t, "settings-done", "", "Done")
                            .on_click(cx.listener(|this, _, _, cx| this.close_settings(cx))),
                    ),
            );

        panel.into_any_element()
    }
}
