use gpui::{AnyElement, Context, Div, Stateful, div, prelude::*, px};

use crate::app::{Downloader, Filter};
use crate::model::QueueId;
use crate::ui::icon;
use crate::ui::theme::Theme;

pub(crate) fn nav(
    t: Theme,
    ix: usize,
    icon_name: &str,
    label: &str,
    count: usize,
    active: bool,
) -> Stateful<Div> {
    let color = if active { t.accent_text } else { t.text_2 };
    div()
        .id(("nav", ix))
        .flex()
        .items_center()
        .gap_3()
        .px_3()
        .py(px(7.))
        .rounded_lg()
        .text_sm()
        .text_color(color)
        .cursor_pointer()
        .when(active, |d| d.bg(t.accent_bg))
        .when(!active, |d| d.hover(move |s| s.bg(t.surface)))
        .child(icon(icon_name, 18., color))
        .child(label.to_string())
        .child(
            div()
                .ml_auto()
                .text_xs()
                .text_color(if active { t.accent_text } else { t.muted })
                .child(count.to_string()),
        )
}

impl Downloader {
    pub fn render_sidebar(&self, t: Theme, cx: &mut Context<Self>) -> Div {
        let statuses = [
            (Filter::All, "list", "All"),
            (Filter::Active, "download", "Active"),
            (Filter::Queued, "clock", "Queued"),
            (Filter::Paused, "player-pause", "Paused"),
            (Filter::Done, "circle-check", "Done"),
            (Filter::Failed, "alert-circle", "Failed"),
        ];
        let queues = [
            (Filter::Queue(QueueId::Main), "stack-2", "Main"),
            (Filter::Queue(QueueId::Overnight), "moon", "Overnight"),
        ];

        let mut ix = 0usize;
        let mut make = |items: &[(Filter, &'static str, &'static str)]| -> Vec<AnyElement> {
            items
                .iter()
                .map(|(f, icon_name, label)| {
                    let f = *f;
                    ix += 1;
                    nav(t, ix, icon_name, label, self.count(f), self.filter == f)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.filter = f;
                            cx.notify();
                        }))
                        .into_any_element()
                })
                .collect()
        };
        let status_nav = make(&statuses);
        let queue_nav = make(&queues);

        div()
            .w(px(156.))
            .flex_shrink_0()
            .h_full()
            .border_r(t.hair)
            .border_color(t.border)
            .px_2()
            .pb_3()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(
                div()
                    .px_3()
                    .pt_3()
                    .pb_1()
                    .text_xs()
                    .text_color(t.muted)
                    .child("Status"),
            )
            .children(status_nav)
            .child(
                div()
                    .px_3()
                    .pt_4()
                    .pb_1()
                    .text_xs()
                    .text_color(t.muted)
                    .child("Queues"),
            )
            .children(queue_nav)
    }
}
