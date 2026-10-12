use gpui::{AnyElement, Context, FontWeight, div, prelude::*, px};

use crate::app::Downloader;
use crate::model::{Status, format_when, human_speed, open_path};
use crate::ui::text_link;
use crate::ui::theme::Theme;

impl Downloader {
    pub fn render_details(&self, t: Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let item = self.state.item(self.selected?)?;
        let id = item.id;
        let run = self.runs.get(&id);

        let kv = |key: &'static str, value: String| {
            div()
                .flex()
                .gap_3()
                .text_xs()
                .child(
                    div()
                        .w(px(52.))
                        .flex_shrink_0()
                        .text_color(t.muted)
                        .child(key),
                )
                .child(div().min_w_0().truncate().text_color(t.text_2).child(value))
        };

        let graph: AnyElement = match run {
            Some(run) if item.status == Status::Active && !run.samples.is_empty() => {
                let peak = run.samples.iter().cloned().fold(1.0_f32, f32::max);
                let bars: Vec<AnyElement> = run
                    .samples
                    .iter()
                    .map(|v| {
                        div()
                            .w(px(3.))
                            .h(px((v / peak * 40.0).max(2.0)))
                            .rounded_sm()
                            .bg(t.accent)
                            .into_any_element()
                    })
                    .collect();
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_xs()
                            .text_color(t.muted)
                            .child(format!("Speed · {}", human_speed(run.speed))),
                    )
                    .child(
                        div()
                            .flex()
                            .items_end()
                            .gap(px(1.))
                            .h(px(42.))
                            .children(bars),
                    )
                    .into_any_element()
            }
            _ => div()
                .text_xs()
                .text_color(t.muted)
                .child("Not downloading")
                .into_any_element(),
        };

        let dir = item.dir.clone();
        let url = item.url.clone();
        let url2 = item.url.clone();

        Some(
            div()
                .flex()
                .gap_4()
                .items_center()
                .px_4()
                .py_3()
                .border_t(t.hair)
                .border_color(t.border_strong)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .truncate()
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .child(item.title.clone()),
                        )
                        .child(kv("Source", item.url.clone()))
                        .child(kv("Save to", item.dir.clone()))
                        .child(kv(
                            "Added",
                            format!("{} · {} queue", format_when(item.added), item.queue.label()),
                        ))
                        .child(
                            div()
                                .flex()
                                .gap_4()
                                .pt_1()
                                .child(
                                    text_link(t, "det-folder", "Open folder")
                                        .on_click(cx.listener(move |_, _, _, _| open_path(&dir))),
                                )
                                .child(text_link(t, "det-copy", "Copy link").on_click(cx.listener(
                                    move |_, _, _, cx| {
                                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                            url.clone(),
                                        ))
                                    },
                                )))
                                .child(
                                    text_link(t, "det-open", "Open source page").on_click(
                                        cx.listener(move |_, _, _, cx| cx.open_url(&url2)),
                                    ),
                                ),
                        ),
                )
                .child(div().w(px(150.)).flex_shrink_0().child(graph))
                .into_any_element(),
        )
    }
}
