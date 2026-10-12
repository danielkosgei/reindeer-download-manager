pub mod actions;
pub mod query;
pub mod scheduler;

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use gpui::{
    AnyElement, AnyWindowHandle, Context, Entity, FocusHandle, MouseButton, Pixels, Point, Window,
    div, prelude::*,
};

use crate::dialogs::add::AddDialog;
use crate::model::{QueueId, State, free_space};
use crate::ui::text_field::TextField;
use crate::ui::theme::Theme;

pub struct Run {
    pub stop: Arc<AtomicBool>,
    pub speed: f64,
    pub eta: Option<u64>,
    pub samples: VecDeque<f32>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    All,
    Active,
    Queued,
    Paused,
    Done,
    Failed,
    Queue(QueueId),
}

#[derive(Clone, Copy)]
pub enum Overlay {
    None,
    Menu { pos: Point<Pixels>, id: u64 },
    Speed,
}

/// A dropdown in the add or settings dialog. Only one can be open at a time.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PickerId {
    AddFormat,
    AddQuality,
    AddQueue,
    NightFrom,
    NightTo,
}

pub struct Downloader {
    pub focus: FocusHandle,
    pub state: State,
    pub runs: HashMap<u64, Run>,
    pub filter: Filter,
    pub selected: Option<u64>,
    pub expanded: HashSet<u64>,
    pub search: Entity<TextField>,
    pub overlay: Overlay,
    pub add: Option<AddDialog>,
    pub open_picker: Option<PickerId>,
    pub add_window: Option<AnyWindowHandle>,
    pub settings_window: Option<AnyWindowHandle>,
    pub banner: Option<String>,
    pub last_clip: String,
    pub free_space: String,
    pub dirty: bool,
    pub ticks: u64,
}

pub(crate) fn looks_like_url(text: &str) -> bool {
    (text.starts_with("http://") || text.starts_with("https://"))
        && !text.contains(char::is_whitespace)
        && text.len() < 2000
}

impl Downloader {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Re-render when the system switches between light and dark.
        cx.observe_window_appearance(window, |_, _, cx| cx.notify())
            .detach();

        let state = State::load();
        let search = cx.new(|cx| TextField::new(cx, "Search", Some("search"), false));
        cx.observe(&search, |_, _, cx| cx.notify()).detach();

        // One-second heartbeat: starts queued items, enforces the overnight window,
        // watches the clipboard, and saves state.
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                if this.update(cx, |this, cx| this.tick(cx)).is_err() {
                    break;
                }
            }
        })
        .detach();

        let free = free_space(&state.settings.dir);
        Self {
            focus: cx.focus_handle(),
            state,
            runs: HashMap::new(),
            filter: Filter::All,
            selected: None,
            expanded: HashSet::new(),
            search,
            overlay: Overlay::None,
            add: None,
            open_picker: None,
            add_window: None,
            settings_window: None,
            banner: None,
            last_clip: String::new(),
            free_space: free,
            dirty: false,
            ticks: 0,
        }
    }

    pub fn close_overlay(&mut self, cx: &mut Context<Self>) {
        self.overlay = Overlay::None;
        cx.notify();
    }

    /// Save state and stop yt-dlp child processes before the app exits.
    pub(crate) fn shutdown(&mut self) {
        self.state.save();
        for run in self.runs.values() {
            run.stop.store(true, Ordering::Relaxed);
        }
        let _ = std::process::Command::new("pkill")
            .args(["-TERM", "-P", &std::process::id().to_string()])
            .status();
    }
}

impl Render for Downloader {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::new(window);
        let viewport = window.viewport_size();

        let overlay_kind = self.overlay;
        let overlay: Option<AnyElement> = match overlay_kind {
            Overlay::None => None,
            Overlay::Menu { pos, id } => Some(self.render_menu(t, pos, id, viewport, cx)),
            Overlay::Speed => Some(self.render_speed(t, cx)),
        };

        let main_column = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .children(self.render_banner(t, cx))
            .child(self.render_list(t, cx))
            .children(self.render_details(t, cx));

        div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(t.bg)
            .text_color(t.text)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_root_key))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    if matches!(this.overlay, Overlay::Menu { .. } | Overlay::Speed) {
                        this.overlay = Overlay::None;
                        cx.notify();
                    }
                    window.focus(&this.focus, cx);
                }),
            )
            .child(self.render_toolbar(t, cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .child(self.render_sidebar(t, cx))
                    .child(main_column),
            )
            .child(self.render_status_bar(t, cx))
            .children(overlay)
    }
}
