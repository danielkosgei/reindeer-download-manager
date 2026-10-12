mod app;
mod dialogs;
mod model;
mod ui;
mod views;
mod ytdlp;

use gpui::{
    AnyWindowHandle, App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px,
    size,
};

use app::Downloader;
use ui::icons::Assets;

fn main() {
    gpui_platform::application()
        .with_assets(Assets)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(980.), px(740.)), cx);
            let window = cx
                .open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(bounds)),
                        titlebar: Some(TitlebarOptions {
                            title: Some("Reindeer".into()),
                            ..Default::default()
                        }),
                        window_min_size: Some(size(px(760.), px(520.))),
                        ..Default::default()
                    },
                    |window, cx| cx.new(|cx| Downloader::new(window, cx)),
                )
                .unwrap();

            let view = window.update(cx, |_, _, cx| cx.entity()).unwrap();
            let main_id = AnyWindowHandle::from(window).window_id();
            cx.on_window_closed(move |cx, window_id| {
                if window_id == main_id {
                    view.update(cx, |this, _| this.shutdown());
                    cx.quit();
                } else {
                    view.update(cx, |this, cx| this.dialog_closed(window_id, cx));
                }
            })
            .detach();

            window
                .update(cx, |view, window, cx| {
                    window.focus(&view.focus, cx);
                    cx.activate(true);
                })
                .unwrap();
        });
}
