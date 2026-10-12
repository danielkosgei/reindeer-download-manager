pub mod add;
pub mod settings;

use gpui::{
    App, Bounds, Context, Entity, FocusHandle, Render, TitlebarOptions, Window, WindowBounds,
    WindowOptions, div, prelude::*, px, size,
};

use crate::app::Downloader;
use crate::ui::theme::Theme;

#[derive(Clone, Copy)]
pub enum DialogKind {
    Add,
    Settings,
}

/// Root view of a dialog window. It draws the panel from the main `Downloader`
/// state, so the main window and the dialog share one source of truth.
pub struct DialogView {
    app: Entity<Downloader>,
    kind: DialogKind,
    pub focus: FocusHandle,
}

impl DialogView {
    pub fn new(app: Entity<Downloader>, kind: DialogKind, cx: &mut Context<Self>) -> Self {
        cx.observe(&app, |_, _, cx| cx.notify()).detach();
        Self {
            app,
            kind,
            focus: cx.focus_handle(),
        }
    }
}

impl Render for DialogView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::new(window);
        let kind = self.kind;
        let panel = self.app.update(cx, |app, cx| match kind {
            DialogKind::Add => app.render_add(t, cx),
            DialogKind::Settings => app.render_settings(t, cx),
        });

        div()
            .size_full()
            .bg(t.bg)
            .text_color(t.text)
            .track_focus(&self.focus)
            .on_key_down(|ev, window, _| {
                if ev.keystroke.key == "escape" {
                    window.remove_window();
                }
            })
            .child(panel)
    }
}

pub fn dialog_options(title: &str, width: f32, height: f32, cx: &App) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(width), px(height)),
            cx,
        ))),
        titlebar: Some(TitlebarOptions {
            title: Some(title.to_string().into()),
            ..Default::default()
        }),
        window_min_size: Some(size(px(420.), px(320.))),
        ..Default::default()
    }
}

impl Downloader {
    pub fn open_settings(&mut self, cx: &mut Context<Self>) {
        if let Some(handle) = self.settings_window {
            let _ = handle.update(cx, |_, window, _| window.activate_window());
            return;
        }

        // Deferred for the same reason as `open_add`.
        let app = cx.entity();
        let options = dialog_options("Settings", 500., 560., cx);
        let app_for_window = app.clone();
        cx.defer(move |cx| {
            let handle = cx.open_window(options, move |window, cx| {
                let view = cx.new(|cx| DialogView::new(app_for_window, DialogKind::Settings, cx));
                let focus = view.read(cx).focus.clone();
                window.focus(&focus, cx);
                view
            });
            if let Ok(handle) = handle {
                app.update(cx, |this, _| this.settings_window = Some(handle.into()));
            }
        });
        cx.notify();
    }

    pub fn close_settings(&mut self, cx: &mut Context<Self>) {
        let handle = self.settings_window.take();
        self.close_dialog(handle, cx);
        cx.notify();
    }

    /// Closes a dialog window. Deferred because the window may be the one currently
    /// handling the event, and it can't be updated while it is borrowed.
    pub fn close_dialog(&mut self, handle: Option<gpui::AnyWindowHandle>, cx: &mut Context<Self>) {
        if let Some(handle) = handle {
            cx.defer(move |cx| {
                let _ = handle.update(cx, |_, window, _| window.remove_window());
            });
        }
    }

    /// Clears dialog state when its window closes, however it was closed.
    pub fn dialog_closed(&mut self, id: gpui::WindowId, cx: &mut Context<Self>) {
        if self.add_window.is_some_and(|h| h.window_id() == id) {
            self.add_window = None;
            self.add = None;
        }
        if self.settings_window.is_some_and(|h| h.window_id() == id) {
            self.settings_window = None;
        }
        cx.notify();
    }
}
