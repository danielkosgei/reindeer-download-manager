use gpui::{AnyElement, Context, PathPromptOptions, Pixels, div, prelude::*, px};

use crate::app::{Downloader, PickerId};
use crate::dialogs::add::Found;
use crate::model::QueueId;
use crate::ui::theme::Theme;
use crate::ui::{CheckState, button, checkbox, icon, option_row, picker, primary_button};
use crate::ytdlp::{Format, Quality};

impl Downloader {
    pub fn render_add(
        &mut self,
        t: Theme,
        max_height: Pixels,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let count = self.add_count();
        let open = self.open_picker;
        let Some(add) = self.add.as_ref() else {
            return div().into_any_element();
        };

        // Preview area
        let preview: AnyElement = if add.fetching {
            div()
                .text_sm()
                .text_color(t.text_2)
                .child("Fetching link info…")
                .into_any_element()
        } else if let Some(err) = &add.error {
            div()
                .text_sm()
                .text_color(t.danger)
                .child(err.clone())
                .into_any_element()
        } else {
            match &add.found {
                None => div()
                    .text_sm()
                    .text_color(t.muted)
                    .child("Paste one or more links, one per line.")
                    .into_any_element(),
                Some(Found::Video { info, .. }) => summary_row(
                    t,
                    "player-play",
                    info.title.clone(),
                    format!("{} · {} · {}", info.uploader, info.duration, info.meta),
                )
                .into_any_element(),
                Some(Found::Batch(links)) => summary_row(
                    t,
                    "list",
                    format!("{} links", links.len()),
                    "Titles appear once each download starts.".to_string(),
                )
                .into_any_element(),
                Some(Found::Playlist {
                    title,
                    uploader,
                    total,
                    entries,
                    ..
                }) => {
                    let mut sub = format!("Playlist · {uploader} · {} videos", entries.len());
                    if !total.is_empty() {
                        sub.push_str(&format!(" · {total}"));
                    }
                    summary_row(t, "playlist", title.clone(), sub).into_any_element()
                }
            }
        };

        // Playlist checklist
        let checklist: Option<AnyElement> = match &add.found {
            Some(Found::Playlist {
                entries,
                checked,
                already,
                ..
            }) => {
                let on = checked.iter().filter(|c| **c).count();
                let state = if on == 0 {
                    CheckState::Off
                } else if on == checked.len() {
                    CheckState::On
                } else {
                    CheckState::Partial
                };
                let rows: Vec<AnyElement> = entries
                    .iter()
                    .enumerate()
                    .map(|(ix, e)| {
                        let is_on = checked[ix];
                        div()
                            .id(("entry", ix))
                            .flex()
                            .items_center()
                            .gap_3()
                            .px_3()
                            .py(px(7.))
                            .border_t(t.hair)
                            .border_color(t.border)
                            .text_sm()
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(Found::Playlist { checked, .. }) =
                                    this.add.as_mut().and_then(|a| a.found.as_mut())
                                {
                                    checked[ix] = !checked[ix];
                                }
                                cx.notify();
                            }))
                            .child(checkbox(
                                t,
                                if is_on {
                                    CheckState::On
                                } else {
                                    CheckState::Off
                                },
                            ))
                            .child(
                                div()
                                    .w(px(22.))
                                    .text_color(t.muted)
                                    .child(format!("{:02}", ix + 1)),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_color(if is_on { t.text } else { t.text_2 })
                                    .child(e.title.clone()),
                            )
                            .when(already[ix], |d| {
                                d.child(
                                    div()
                                        .text_xs()
                                        .text_color(t.success)
                                        .child("Already downloaded"),
                                )
                            })
                            .child(div().text_color(t.text_2).child(e.duration.clone()))
                            .into_any_element()
                    })
                    .collect();

                Some(
                    div()
                        .border(t.hair)
                        .border_color(t.border)
                        .rounded_lg()
                        .overflow_hidden()
                        .child(
                            div()
                                .id("select-all")
                                .flex()
                                .items_center()
                                .justify_between()
                                .px_3()
                                .py_2()
                                .bg(t.surface)
                                .text_sm()
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Some(Found::Playlist { checked, .. }) =
                                        this.add.as_mut().and_then(|a| a.found.as_mut())
                                    {
                                        let all = checked.iter().all(|c| *c);
                                        checked.iter_mut().for_each(|c| *c = !all);
                                    }
                                    cx.notify();
                                }))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_3()
                                        .child(checkbox(t, state))
                                        .child("Select all"),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(t.text_2)
                                        .child(format!("{on} of {}", checked.len())),
                                ),
                        )
                        .child(
                            div()
                                .id("entries")
                                .max_h(px(190.))
                                .overflow_y_scroll()
                                .children(rows),
                        )
                        .into_any_element(),
                )
            }
            _ => None,
        };

        let add_label = if count == 0 {
            "Add to queue".to_string()
        } else {
            format!("Add {count} to queue")
        };

        let panel = div()
            .id("add-dialog")
            .w(px(540.))
            .max_h(max_height)
            .overflow_y_scroll()
            .p_5()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div().flex().justify_between().items_center().child(
                    div()
                        .text_base()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .child("Add download"),
                ),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(div().flex_1().min_w_0().child(add.url.clone()))
                    .child(
                        button(t, "add-paste", "clipboard", "Paste")
                            .on_click(cx.listener(|this, _, _, cx| this.add_paste(cx))),
                    ),
            )
            .child(div().min_h(px(54.)).flex().items_center().child(preview))
            .children(checklist)
            .child(
                div()
                    .flex()
                    .gap_3()
                    .child(picker(
                        t,
                        "add-format",
                        "Format",
                        Format::ALL[add.format_ix].label(),
                        open == Some(PickerId::AddFormat),
                        cx.listener(|this, _, _, cx| this.toggle_picker(PickerId::AddFormat, cx)),
                        Format::ALL
                            .iter()
                            .enumerate()
                            .map(|(ix, format)| {
                                option_row(
                                    t,
                                    ("add-format-option", ix),
                                    format.label(),
                                    ix == add.format_ix,
                                    cx.listener(move |this, _, _, cx| {
                                        if let Some(a) = this.add.as_mut() {
                                            a.format_ix = ix;
                                        }
                                        this.open_picker = None;
                                        cx.notify();
                                    }),
                                )
                            })
                            .collect(),
                    ))
                    .child(picker(
                        t,
                        "add-quality",
                        "Quality",
                        Quality::ALL[add.quality_ix].label(),
                        open == Some(PickerId::AddQuality),
                        cx.listener(|this, _, _, cx| this.toggle_picker(PickerId::AddQuality, cx)),
                        Quality::ALL
                            .iter()
                            .enumerate()
                            .map(|(ix, quality)| {
                                option_row(
                                    t,
                                    ("add-quality-option", ix),
                                    quality.label(),
                                    ix == add.quality_ix,
                                    cx.listener(move |this, _, _, cx| {
                                        if let Some(a) = this.add.as_mut() {
                                            a.quality_ix = ix;
                                        }
                                        this.open_picker = None;
                                        cx.notify();
                                    }),
                                )
                            })
                            .collect(),
                    ))
                    .child(picker(
                        t,
                        "add-queue",
                        "Queue",
                        add.queue.label(),
                        open == Some(PickerId::AddQueue),
                        cx.listener(|this, _, _, cx| this.toggle_picker(PickerId::AddQueue, cx)),
                        [QueueId::Main, QueueId::Overnight]
                            .into_iter()
                            .map(|queue| {
                                option_row(
                                    t,
                                    ("add-queue-option", queue as usize),
                                    queue.label(),
                                    queue == add.queue,
                                    cx.listener(move |this, _, _, cx| {
                                        if let Some(a) = this.add.as_mut() {
                                            a.queue = queue;
                                        }
                                        this.open_picker = None;
                                        cx.notify();
                                    }),
                                )
                            })
                            .collect(),
                    )),
            )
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
                    .child(div().flex_1().min_w_0().truncate().child(add.dir.clone()))
                    .child(
                        crate::ui::text_link(t, "add-change-dir", "Change").on_click(cx.listener(
                            |_this, _, _, cx| {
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
                                            if let Some(a) = this.add.as_mut() {
                                                a.dir = dir;
                                            }
                                            cx.notify();
                                        })
                                        .ok();
                                    }
                                })
                                .detach();
                            },
                        )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .border_t(t.hair)
                    .border_color(t.border)
                    .pt_4()
                    .child(
                        div()
                            .id("add-paused")
                            .flex()
                            .items_center()
                            .gap_3()
                            .text_sm()
                            .text_color(t.text_2)
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(a) = this.add.as_mut() {
                                    a.paused = !a.paused;
                                }
                                cx.notify();
                            }))
                            .child(checkbox(
                                t,
                                if add.paused {
                                    CheckState::On
                                } else {
                                    CheckState::Off
                                },
                            ))
                            .child("Add paused"),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(
                                button(t, "add-cancel", "", "Cancel")
                                    .on_click(cx.listener(|this, _, _, cx| this.close_add(cx))),
                            )
                            .child(
                                primary_button(t, "add-confirm", "download", add_label)
                                    .on_click(cx.listener(|this, _, _, cx| this.add_confirm(cx))),
                            ),
                    ),
            );

        panel.into_any_element()
    }
}

pub(crate) fn summary_row(t: Theme, icon_name: &str, title: String, sub: String) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .gap_3()
        .min_w_0()
        .child(
            div()
                .size(px(54.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded_lg()
                .bg(t.surface)
                .border(t.hair)
                .border_color(t.border)
                .child(icon(icon_name, 22., t.muted)),
        )
        .child(
            div()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .child(title),
                )
                .child(div().text_xs().text_color(t.text_2).child(sub)),
        )
}
