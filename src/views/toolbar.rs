use gpui::{Context, Div, MouseButton, div, prelude::*, px};

use crate::app::{Downloader, Overlay};
use crate::ui::theme::Theme;
use crate::ui::{icon_button, primary_button};

impl Downloader {
    pub fn render_toolbar(&self, t: Theme, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .items_center()
            .gap_1()
            .px_3()
            .py_2()
            .border_b(t.hair)
            .border_color(t.border)
            .child(
                primary_button(t, "tb-add", "plus", "Add")
                    .h(px(32.))
                    .on_click(cx.listener(|this, _, _, cx| this.open_add(None, cx))),
            )
            .child(div().w(t.hair).h(px(20.)).mx_2().bg(t.border_strong))
            .child(
                icon_button(t, "tb-resume", "player-play", 32.)
                    .on_click(cx.listener(|this, _, _, cx| this.resume_all(cx))),
            )
            .child(
                icon_button(t, "tb-pause", "player-pause", 32.)
                    .on_click(cx.listener(|this, _, _, cx| this.pause_all(cx))),
            )
            .child(
                icon_button(t, "tb-remove", "trash", 32.).on_click(cx.listener(
                    |this, _, _, cx| {
                        if let Some(id) = this.selected {
                            this.remove_item(id, false, cx);
                        }
                    },
                )),
            )
            .child(div().flex_1())
            .child(div().w(px(210.)).child(self.search.clone()))
            .child(
                icon_button(t, "tb-speed", "gauge", 32.)
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.overlay = if matches!(this.overlay, Overlay::Speed) {
                            Overlay::None
                        } else {
                            Overlay::Speed
                        };
                        cx.notify();
                    })),
            )
            .child(
                icon_button(t, "tb-settings", "settings", 32.).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.open_settings(cx);
                        cx.notify();
                    },
                )),
            )
    }
}
