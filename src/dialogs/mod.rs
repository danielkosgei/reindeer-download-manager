pub mod add;
pub mod settings;

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, Bounds, Context, Entity, FocusHandle, Pixels, Render, Size, TitlebarOptions, Window,
    WindowBounds, WindowOptions, div, prelude::*, px, size,
};

use crate::app::{Downloader, PickerId};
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
    /// Panel size the window was last fitted to. Compared against the content so
    /// the window only resizes when the content changes, not on every frame.
    fitted: Rc<Cell<Option<Size<Pixels>>>>,
}

impl DialogView {
    pub fn new(app: Entity<Downloader>, kind: DialogKind, cx: &mut Context<Self>) -> Self {
        cx.observe(&app, |_, _, cx| cx.notify()).detach();
        Self {
            app,
            kind,
            focus: cx.focus_handle(),
            fitted: Rc::default(),
        }
    }
}

impl Render for DialogView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::new(window);
        let kind = self.kind;
        // Leave room on screen for tall content; the add panel scrolls past this.
        let max_height = window
            .display(cx)
            .map_or(px(800.), |display| display.bounds().size.height * 0.9);
        let panel = self.app.update(cx, |app, cx| match kind {
            DialogKind::Add => app.render_add(t, max_height, cx),
            DialogKind::Settings => app.render_settings(t, cx),
        });

        let fitted = self.fitted.clone();
        div()
            .bg(t.bg)
            .text_color(t.text)
            .track_focus(&self.focus)
            .on_key_down(|ev, window, _| {
                if ev.keystroke.key == "escape" {
                    window.remove_window();
                }
            })
            .on_children_prepainted(move |bounds, window, _| {
                let Some(panel) = bounds.first() else {
                    return;
                };
                let content = panel.size;
                if fitted.get() != Some(content) {
                    fitted.set(Some(content));
                    window.on_next_frame(move |window, _| window.resize(content));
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

    pub fn toggle_picker(&mut self, id: PickerId, cx: &mut Context<Self>) {
        self.open_picker = if self.open_picker == Some(id) {
            None
        } else {
            Some(id)
        };
        cx.notify();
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
