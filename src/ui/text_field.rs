use gpui::{
    App, Context, EventEmitter, FocusHandle, Focusable, KeyDownEvent, MouseButton, SharedString,
    Window, div, prelude::*, px,
};

use crate::ui::icon;
use crate::ui::theme::Theme;

pub enum TextEvent {
    Submit,
    Changed,
    Pasted,
    Cancel,
}

/// A small text input: typing, cursor keys, backspace/delete, and Ctrl+V.
/// With `multiline` set it accepts pasted line breaks and replaces its content on paste.
pub struct TextField {
    focus_handle: FocusHandle,
    text: String,
    cursor: usize,
    placeholder: SharedString,
    icon: Option<&'static str>,
    multiline: bool,
}

impl EventEmitter<TextEvent> for TextField {}

impl Focusable for TextField {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl TextField {
    pub fn new(
        cx: &mut Context<Self>,
        placeholder: &str,
        icon: Option<&'static str>,
        multiline: bool,
    ) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            text: String::new(),
            cursor: 0,
            placeholder: SharedString::from(placeholder.to_string()),
            icon,
            multiline,
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn set_text(&mut self, text: String, cx: &mut Context<Self>) {
        self.cursor = text.len();
        self.text = text;
        cx.notify();
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        window.focus(&self.focus_handle, cx);
    }

    fn insert(&mut self, s: &str) {
        self.text.insert_str(self.cursor, s);
        self.cursor += s.len();
    }

    fn prev_boundary(&self) -> usize {
        self.text[..self.cursor]
            .char_indices()
            .next_back()
            .map(|(i, _)| i)
            .unwrap_or(0)
    }

    fn next_boundary(&self) -> usize {
        self.text[self.cursor..]
            .chars()
            .next()
            .map(|c| self.cursor + c.len_utf8())
            .unwrap_or(self.cursor)
    }

    fn paste(&mut self, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            return;
        };
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        if self.multiline {
            self.text.clear();
            self.cursor = 0;
            self.insert(text.trim());
        } else {
            self.insert(text.replace('\n', " ").trim());
        }
        cx.emit(TextEvent::Changed);
        cx.emit(TextEvent::Pasted);
        cx.notify();
    }

    fn on_key_down(&mut self, ev: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let ks = &ev.keystroke;
        let mods = ks.modifiers;

        if mods.secondary() {
            match ks.key.as_str() {
                "v" => self.paste(cx),
                "backspace" => {
                    self.text.clear();
                    self.cursor = 0;
                    cx.emit(TextEvent::Changed);
                    cx.notify();
                }
                _ => {}
            }
            cx.stop_propagation();
            return;
        }

        match ks.key.as_str() {
            "enter" => cx.emit(TextEvent::Submit),
            "escape" => cx.emit(TextEvent::Cancel),
            "backspace" => {
                if self.cursor > 0 {
                    let prev = self.prev_boundary();
                    self.text.replace_range(prev..self.cursor, "");
                    self.cursor = prev;
                    cx.emit(TextEvent::Changed);
                }
            }
            "delete" => {
                if self.cursor < self.text.len() {
                    let next = self.next_boundary();
                    self.text.replace_range(self.cursor..next, "");
                    cx.emit(TextEvent::Changed);
                }
            }
            "left" => self.cursor = self.prev_boundary(),
            "right" => self.cursor = self.next_boundary(),
            "home" => self.cursor = 0,
            "end" => self.cursor = self.text.len(),
            _ => {
                if mods.alt {
                    return;
                }
                match ks.key_char.as_ref() {
                    Some(typed) if !typed.is_empty() && typed.chars().all(|c| !c.is_control()) => {
                        self.insert(typed);
                        cx.emit(TextEvent::Changed);
                    }
                    _ => return,
                }
            }
        }
        cx.notify();
        cx.stop_propagation();
    }
}

impl Render for TextField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::new(window);
        let focused = self.focus_handle.is_focused(window);
        let empty = self.text.is_empty();
        let before = self.text[..self.cursor].replace('\n', "  ");
        let after = self.text[self.cursor..].replace('\n', "  ");
        let placeholder = self.placeholder.clone();
        let show_placeholder = empty && !focused;

        div()
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::on_key_down))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    window.focus(&this.focus_handle, cx);
                    cx.stop_propagation();
                }),
            )
            .flex()
            .items_center()
            .gap_2()
            .h(px(36.))
            .px_3()
            .rounded_lg()
            .border(t.hair)
            .border_color(if focused { t.accent } else { t.border_strong })
            .bg(t.bg)
            .text_sm()
            .text_color(t.text)
            .overflow_hidden()
            .when_some(self.icon, |d, name| d.child(icon(name, 16., t.muted)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .when(show_placeholder, |d| {
                        d.child(div().text_color(t.muted).child(placeholder))
                    })
                    .when(!show_placeholder, |d| {
                        d.child(before)
                            .when(focused, |d| {
                                d.child(div().w(px(1.)).h(px(16.)).bg(t.accent))
                            })
                            .child(after)
                    }),
            )
    }
}
