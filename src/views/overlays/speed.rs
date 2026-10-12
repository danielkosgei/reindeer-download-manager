use gpui::{AnyElement, Context, FontWeight, div, prelude::*, px};

use crate::app::{Downloader, Overlay};
use crate::model::hour_label;
use crate::ui::theme::Theme;
use crate::ui::{icon, icon_button, text_link, toggle};

impl Downloader {
    pub fn render_speed(&self, t: Theme, cx: &mut Context<Self>) -> AnyElement {
        let s = &self.state.settings;
        let dim = !s.limit_on;
        let limit_color = if dim { t.muted } else { t.text };

        div()
            .absolute()
            .top(px(52.))
            .right(px(8.))
            .w(px(280.))
            .p_4()
            .bg(t.bg)
            .border(t.hair)
            .border_color(t.border_strong)
            .rounded_xl()
            .shadow_md()
            .occlude()
            .flex()
            .flex_col()
            .gap_3()
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .id("limit-toggle")
                    .flex()
                    .items_center()
                    .justify_between()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.settings.limit_on = !this.state.settings.limit_on;
                        this.dirty = true;
                        cx.notify();
                    }))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .child("Speed limit"),
                    )
                    .child(toggle(t, s.limit_on)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_sm()
                    .text_color(limit_color)
                    .child("Limit to")
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(icon_button(t, "limit-minus", "minus", 28.).on_click(
                                cx.listener(|this, _, _, cx| {
                                    let mb = this.state.settings.limit_mb;
                                    this.state.settings.limit_mb = if mb > 10 {
                                        mb - 5
                                    } else {
                                        mb.saturating_sub(1).max(1)
                                    };
                                    this.dirty = true;
                                    cx.notify();
                                }),
                            ))
                            .child(
                                div()
                                    .w(px(56.))
                                    .flex()
                                    .justify_center()
                                    .child(format!("{} MB/s", s.limit_mb)),
                            )
                            .child(icon_button(t, "limit-plus", "plus", 28.).on_click(
                                cx.listener(|this, _, _, cx| {
                                    let mb = this.state.settings.limit_mb;
                                    this.state.settings.limit_mb =
                                        if mb >= 10 { (mb + 5).min(200) } else { mb + 1 };
                                    this.dirty = true;
                                    cx.notify();
                                }),
                            )),
                    ),
            )
            .child(div().h(t.hair).bg(t.border))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_sm()
                    .child("Simultaneous downloads")
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(
                                icon_button(t, "sim-minus", "minus", 28.).on_click(cx.listener(
                                    |this, _, _, cx| {
                                        let n = this.state.settings.max_active;
                                        this.state.settings.max_active = n.saturating_sub(1).max(1);
                                        this.dirty = true;
                                        cx.notify();
                                    },
                                )),
                            )
                            .child(
                                div()
                                    .w(px(20.))
                                    .flex()
                                    .justify_center()
                                    .child(format!("{}", s.max_active)),
                            )
                            .child(
                                icon_button(t, "sim-plus", "plus", 28.).on_click(cx.listener(
                                    |this, _, _, cx| {
                                        let n = this.state.settings.max_active;
                                        this.state.settings.max_active = (n + 1).min(8);
                                        this.dirty = true;
                                        cx.notify();
                                    },
                                )),
                            ),
                    ),
            )
            .child(div().h(t.hair).bg(t.border))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_sm()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(icon("moon", 16., t.text_2))
                            .child("Overnight queue"),
                    )
                    .child(div().text_color(t.text_2).child(format!(
                        "{} to {}",
                        hour_label(s.night_from),
                        hour_label(s.night_to)
                    ))),
            )
            .child(
                text_link(t, "edit-settings", "Edit in settings").on_click(cx.listener(
                    |this, _, _, cx| {
                        this.overlay = Overlay::None;
                        this.open_settings(cx);
                        cx.notify();
                    },
                )),
            )
            .into_any_element()
    }
}
