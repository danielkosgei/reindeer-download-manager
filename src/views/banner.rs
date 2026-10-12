use gpui::{AnyElement, Context, div, prelude::*};

use crate::app::Downloader;
use crate::ui::theme::Theme;
use crate::ui::{icon, icon_button, text_link};

impl Downloader {
    pub fn render_banner(&self, t: Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let url = self.banner.clone()?;
        let add_url = url.clone();
        Some(
            div()
                .flex()
                .items_center()
                .gap_3()
                .mx_3()
                .mt_3()
                .px_3()
                .py_2()
                .rounded_lg()
                .bg(t.accent_bg)
                .text_sm()
                .text_color(t.accent_text)
                .child(icon("link", 16., t.accent_text))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(format!("Link copied: {url}")),
                )
                .child(text_link(t, "banner-add", "Add").on_click(
                    cx.listener(move |this, _, _, cx| this.open_add(Some(add_url.clone()), cx)),
                ))
                .child(
                    icon_button(t, "banner-dismiss", "x", 24.).on_click(cx.listener(
                        |this, _, _, cx| {
                            this.banner = None;
                            cx.notify();
                        },
                    )),
                )
                .into_any_element(),
        )
    }
}
