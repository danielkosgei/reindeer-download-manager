use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, Rgba, SharedString, Stateful, Svg, Window, div,
    prelude::*, px, svg,
};

use crate::ui::theme::Theme;

pub fn icon(name: &str, size_px: f32, color: Rgba) -> Svg {
    svg()
        .path(format!("icons/{name}.svg"))
        .size(px(size_px))
        .flex_shrink_0()
        .text_color(color)
}

pub fn button(
    t: Theme,
    id: impl Into<ElementId>,
    icon_name: &str,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .gap_2()
        .h(px(36.))
        .px_3()
        .rounded_lg()
        .border(t.hair)
        .border_color(t.border_strong)
        .bg(t.bg)
        .text_sm()
        .text_color(t.text)
        .cursor_pointer()
        .whitespace_nowrap()
        .hover(move |s| s.bg(t.surface))
        .when(!icon_name.is_empty(), |d| {
            d.child(icon(icon_name, 16., t.text_2))
        })
        .child(label.into())
}

pub fn primary_button(
    t: Theme,
    id: impl Into<ElementId>,
    icon_name: &str,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .gap_2()
        .h(px(36.))
        .px_4()
        .rounded_lg()
        .bg(t.accent)
        .text_sm()
        .text_color(t.on_accent)
        .cursor_pointer()
        .whitespace_nowrap()
        .hover(move |s| s.bg(t.accent_hover))
        .when(!icon_name.is_empty(), |d| {
            d.child(icon(icon_name, 16., t.on_accent))
        })
        .child(label.into())
}

pub fn icon_button(
    t: Theme,
    id: impl Into<ElementId>,
    icon_name: &str,
    size_px: f32,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .size(px(size_px))
        .flex_shrink_0()
        .rounded_md()
        .cursor_pointer()
        .hover(move |s| s.bg(t.surface))
        .child(icon(icon_name, 18., t.text_2))
}

/// Small accent-colored text that acts as a link.
pub fn text_link(
    t: Theme,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    div()
        .id(id)
        .text_sm()
        .text_color(t.accent_text)
        .cursor_pointer()
        .whitespace_nowrap()
        .hover(move |s| s.text_color(t.accent))
        .child(label.into())
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CheckState {
    Off,
    On,
    Partial,
}

pub fn checkbox(t: Theme, state: CheckState) -> Div {
    let on = state != CheckState::Off;
    div()
        .size(px(16.))
        .flex_shrink_0()
        .rounded(px(4.))
        .flex()
        .items_center()
        .justify_center()
        .when(on, |d| {
            d.bg(t.accent).child(icon(
                if state == CheckState::Partial {
                    "minus"
                } else {
                    "check"
                },
                12.,
                t.on_accent,
            ))
        })
        .when(!on, |d| d.border(t.hair).border_color(t.border_strong))
}

pub fn toggle(t: Theme, on: bool) -> Div {
    div()
        .relative()
        .w(px(34.))
        .h(px(20.))
        .flex_shrink_0()
        .rounded_full()
        .bg(if on { t.accent } else { t.border_strong })
        .child(
            div()
                .absolute()
                .top(px(2.))
                .left(px(if on { 16. } else { 2. }))
                .size(px(16.))
                .rounded_full()
                .bg(gpui::white()),
        )
}

/// A labelled box that cycles through its options when clicked.
/// A labelled dropdown. `options` is shown in place under the trigger while `open`.
pub fn picker(
    t: Theme,
    id: &'static str,
    label: &'static str,
    value: impl Into<SharedString>,
    open: bool,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    options: Vec<AnyElement>,
) -> Div {
    let mut field = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(div().mb_1().text_xs().text_color(t.text_2).child(label))
        .child(
            div()
                .id(id)
                .flex()
                .items_center()
                .justify_between()
                .h(px(36.))
                .px_3()
                .rounded_lg()
                .border(t.hair)
                .border_color(if open { t.accent } else { t.border_strong })
                .bg(t.bg)
                .text_sm()
                .text_color(t.text)
                .cursor_pointer()
                .hover(move |s| s.bg(t.surface))
                .on_click(on_toggle)
                .child(value.into())
                .child(icon("chevron-down", 16., t.muted)),
        );
    if open {
        field = field.child(
            div()
                .id(SharedString::from(format!("{id}-options")))
                .mt_1()
                .py_1()
                .max_h(px(220.))
                .overflow_y_scroll()
                .rounded_lg()
                .border(t.hair)
                .border_color(t.border)
                .bg(t.bg)
                .flex()
                .flex_col()
                .children(options),
        );
    }
    field
}

/// One row in an open `picker`. The selected row shows a check mark.
pub fn option_row(
    t: Theme,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
    on_select: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_between()
        .h(px(32.))
        .px_3()
        .text_sm()
        .text_color(if selected { t.accent } else { t.text })
        .cursor_pointer()
        .hover(move |s| s.bg(t.surface))
        .on_click(on_select)
        .child(label.into())
        .children(selected.then(|| icon("check", 16., t.accent)))
        .into_any_element()
}
