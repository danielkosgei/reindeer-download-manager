use gpui::{
    AnyElement, Context, Div, MouseButton, MouseDownEvent, Stateful, div, prelude::*, px, relative,
};

use crate::app::query::Row;
use crate::app::{Downloader, Overlay};
use crate::model::{
    QueueId, Status, format_when, hour_label, human_bytes, human_eta, human_speed, open_path,
};
use crate::ui::theme::Theme;
use crate::ui::{icon, icon_button};

pub(crate) fn col(t: Theme, width: f32, text: String) -> Div {
    div()
        .w(px(width))
        .flex_shrink_0()
        .flex()
        .justify_end()
        .text_xs()
        .text_color(t.text_2)
        .child(text)
}

impl Downloader {
    pub fn render_list(&self, t: Theme, cx: &mut Context<Self>) -> AnyElement {
        let rows = self.visible_rows(cx);
        let empty = rows.is_empty();
        let elements: Vec<AnyElement> = rows.iter().map(|r| self.render_row(t, r, cx)).collect();

        let header = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(14.))
            .py(px(8.))
            .text_xs()
            .text_color(t.muted)
            .child(div().w(px(20.)))
            .child(div().flex_1().child("Name"))
            .child(col(t, 58., "Size".into()))
            .child(col(t, 64., "Speed".into()))
            .child(col(t, 50., "Left".into()))
            .child(div().w(px(24.)));

        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(header)
            .child(
                div()
                    .id("list")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .children(elements)
                    .when(empty, |d| {
                        d.child(
                            div()
                                .p_6()
                                .text_sm()
                                .text_color(t.muted)
                                .child("Nothing here. Choose Add or copy a video link."),
                        )
                    }),
            )
            .into_any_element()
    }

    pub(crate) fn render_row(&self, t: Theme, row: &Row, cx: &mut Context<Self>) -> AnyElement {
        let Some(item) = self.state.item(row.id) else {
            return div().into_any_element();
        };
        let id = item.id;
        let child = row.depth > 0;
        let selected = self.selected == Some(id);
        let run = self.runs.get(&id);

        let group = item.is_group.then(|| self.group_info(id));
        let (status, fraction, total, speed, eta) = match &group {
            Some(g) => (g.status.clone(), g.fraction, g.total, g.speed, g.eta),
            None => (
                item.status.clone(),
                item.fraction,
                item.total,
                run.map(|r| r.speed).unwrap_or(0.0),
                run.and_then(|r| r.eta),
            ),
        };

        let overnight = item.queue == QueueId::Overnight;
        let (icon_name, icon_color) = if group.is_some() {
            ("playlist", t.text_2)
        } else {
            match &status {
                Status::Active => (
                    if item.format.is_audio() {
                        "music"
                    } else {
                        "movie"
                    },
                    t.text_2,
                ),
                Status::Queued => (if overnight { "moon" } else { "clock" }, t.text_2),
                Status::Paused => ("player-pause", t.muted),
                Status::Done => ("circle-check", t.success),
                Status::Failed(_) => ("alert-circle", t.danger),
            }
        };

        let fmt = if item.format.is_audio() {
            item.format.short().to_string()
        } else {
            format!("{} · {}", item.format.short(), item.quality.label())
        };
        let pct = (fraction * 100.0).round() as u32;
        let (sub, sub_color) = if let Some(g) = &group {
            if matches!(status, Status::Done) {
                (format!("All {} videos done", g.count), t.muted)
            } else {
                (format!("{} of {} videos · {fmt}", g.done, g.count), t.muted)
            }
        } else {
            match &status {
                Status::Active => (format!("{pct}% · {fmt}"), t.muted),
                Status::Queued if overnight => (format!("Overnight queue · {fmt}"), t.muted),
                Status::Queued => (format!("Queued · {fmt}"), t.muted),
                Status::Paused => (format!("Paused at {pct}% · {fmt}"), t.muted),
                Status::Failed(e) => (e.clone(), t.danger),
                Status::Done => (
                    format!(
                        "Done {} · {}",
                        item.finished.map(format_when).unwrap_or_default(),
                        item.format.short()
                    ),
                    t.muted,
                ),
            }
        };

        let is_active = matches!(status, Status::Active);
        let show_bar = fraction > 0.0 && !matches!(status, Status::Done);
        let bar_color = if matches!(status, Status::Paused) {
            t.muted
        } else {
            t.accent
        };
        let show_sub = !(child && is_active);

        let left = if is_active {
            human_eta(eta)
        } else if matches!(status, Status::Queued) && overnight {
            hour_label(self.state.settings.night_from)
        } else {
            "–".to_string()
        };
        let speed_text = if is_active {
            human_speed(speed)
        } else {
            "–".to_string()
        };

        let action: Stateful<Div> = if group.is_some() {
            let name = if self.expanded.contains(&id) {
                "chevron-down"
            } else {
                "chevron-right"
            };
            icon_button(t, ("act", id), name, 24.).on_click(cx.listener(move |this, _, _, cx| {
                if !this.expanded.remove(&id) {
                    this.expanded.insert(id);
                }
                cx.notify();
            }))
        } else {
            match &status {
                Status::Active => icon_button(t, ("act", id), "player-pause", 24.)
                    .on_click(cx.listener(move |this, _, _, cx| this.pause_item(id, cx))),
                Status::Queued => icon_button(t, ("act", id), "player-play", 24.)
                    .on_click(cx.listener(move |this, _, _, cx| this.start_now(id, cx))),
                Status::Paused => icon_button(t, ("act", id), "player-play", 24.)
                    .on_click(cx.listener(move |this, _, _, cx| this.resume_item(id, cx))),
                Status::Failed(_) => icon_button(t, ("act", id), "refresh", 24.)
                    .on_click(cx.listener(move |this, _, _, cx| this.resume_item(id, cx))),
                Status::Done => {
                    let dir = item.dir.clone();
                    icon_button(t, ("act", id), "folder-open", 24.)
                        .on_click(cx.listener(move |_, _, _, _| open_path(&dir)))
                }
            }
        };

        let name_col = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .truncate()
                    .text_color(if matches!(status, Status::Paused) {
                        t.text_2
                    } else {
                        t.text
                    })
                    .child(item.title.clone()),
            )
            .when(show_bar, |d| {
                d.child(
                    div()
                        .h(px(4.))
                        .w_full()
                        .mt_1()
                        .rounded_full()
                        .bg(if selected { t.border_strong } else { t.border })
                        .child(
                            div()
                                .h(px(4.))
                                .w(relative(fraction.clamp(0.0, 1.0)))
                                .rounded_full()
                                .bg(bar_color),
                        ),
                )
            })
            .when(show_sub, |d| {
                d.child(
                    div()
                        .mt(px(2.))
                        .truncate()
                        .text_xs()
                        .text_color(sub_color)
                        .child(sub),
                )
            });

        div()
            .id(("row", id))
            .flex()
            .items_center()
            .gap(px(10.))
            .pl(px(if child { 44. } else { 14. }))
            .pr(px(14.))
            .py(px(if child { 6. } else { 9. }))
            .border_t(t.hair)
            .border_color(t.border)
            .text_sm()
            .cursor_pointer()
            .when(selected, |d| d.bg(t.accent_bg))
            .when(!selected, |d| d.hover(move |s| s.bg(t.surface)))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.selected = Some(id);
                cx.notify();
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                    this.selected = Some(id);
                    this.overlay = Overlay::Menu {
                        pos: ev.position,
                        id,
                    };
                    cx.notify();
                }),
            )
            .when(!child, |d| {
                d.child(
                    div()
                        .w(px(20.))
                        .flex_shrink_0()
                        .flex()
                        .justify_center()
                        .child(icon(icon_name, 20., icon_color)),
                )
            })
            .child(name_col)
            .child(col(t, 58., human_bytes(total)))
            .child(col(t, 64., speed_text))
            .child(col(t, 50., left))
            .child(action)
            .into_any_element()
    }
}
