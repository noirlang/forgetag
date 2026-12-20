//! Noir / forgetag UI primitive widgets matching DESIGN.md & @noirlang/components.

use crate::ui::assets::{icon, FONT_DISPLAY, FONT_MONO};
use crate::ui::theme::Theme;
use gpui::{div, prelude::*, px, AnyElement, FontWeight, SharedString};

pub fn kbd(label: &str, theme: Theme) -> AnyElement {
    div()
        .px(px(5.0))
        .py(px(1.5))
        .rounded(px(5.0))
        .border_1()
        .border_color(theme.muted)
        .bg(theme.surface)
        .text_color(theme.dim)
        .font_family(FONT_MONO)
        .text_size(px(11.0))
        .line_height(px(14.0))
        .child(label.to_string())
        .into_any_element()
}

pub fn kind_tile(icon_name: &str, theme: Theme) -> AnyElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .size(px(32.0))
        .rounded(px(8.0))
        .bg(theme.kind_tile_bg)
        .child(icon(icon_name, 17.0, theme.fg))
        .into_any_element()
}

pub fn pill(label: AnyElement, yellow: bool, theme: Theme) -> AnyElement {
    let (bg, color, border) = if yellow {
        (theme.yellow_bg, theme.yellow, theme.yellow_border)
    } else {
        (theme.raised, theme.dim, theme.line)
    };
    div()
        .flex()
        .items_center()
        .px(px(9.0))
        .py(px(2.0))
        .rounded(px(999.0))
        .bg(bg)
        .border_1()
        .border_color(border)
        .text_size(px(12.0))
        .text_color(color)
        .child(label)
        .into_any_element()
}

pub fn skeleton(height_px: f32, radius_px: f32, theme: Theme) -> AnyElement {
    div()
        .w_full()
        .h(px(height_px))
        .rounded(px(radius_px))
        .bg(theme.raised)
        .opacity(0.6)
        .into_any_element()
}

pub fn progress_bar(value: Option<f32>, theme: Theme) -> AnyElement {
    let fraction = value.unwrap_or(0.35).clamp(0.0, 1.0);
    div()
        .w_full()
        .h(px(6.0))
        .rounded(px(999.0))
        .bg(theme.raised)
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(gpui::relative(fraction))
                .rounded(px(999.0))
                .bg(theme.accent),
        )
        .into_any_element()
}

pub fn switch_control(
    id: impl Into<SharedString>,
    checked: bool,
    theme: Theme,
    on_toggle: impl Fn() + 'static,
) -> AnyElement {
    let track_bg = if checked { theme.accent } else { theme.muted };
    let thumb_color = if checked {
        theme.on_accent
    } else {
        theme.bright
    };

    div()
        .id(id.into())
        .w(px(44.0))
        .h(px(24.0))
        .px(px(2.0))
        .rounded(px(999.0))
        .bg(track_bg)
        .flex()
        .items_center()
        .when(checked, |d| d.justify_end())
        .when(!checked, |d| d.justify_start())
        .cursor_pointer()
        .on_click(move |_, _, _| on_toggle())
        .child(div().size(px(20.0)).rounded(px(999.0)).bg(thumb_color))
        .into_any_element()
}

pub fn checkbox_control(
    id: impl Into<SharedString>,
    label: String,
    checked: bool,
    disabled: bool,
    theme: Theme,
    on_toggle: impl Fn() + 'static,
) -> AnyElement {
    let box_bg = if checked { theme.accent } else { theme.sunk };
    let box_border = if checked { theme.accent } else { theme.line };

    div()
        .id(id.into())
        .flex()
        .items_center()
        .gap(px(8.0))
        .py(px(4.0))
        .when(!disabled, |d| {
            d.cursor_pointer().on_click(move |_, _, _| on_toggle())
        })
        .when(disabled, |d| d.opacity(0.45))
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(18.0))
                .rounded(px(999.0))
                .bg(box_bg)
                .border_1()
                .border_color(box_border)
                .when(checked, |d| d.child(icon("check", 12.0, theme.on_accent))),
        )
        .child(div().text_size(px(13.0)).text_color(theme.fg).child(label))
        .into_any_element()
}

pub fn empty_state(
    title: &str,
    body: &str,
    action: Option<AnyElement>,
    theme: Theme,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .px(px(24.0))
        .py(px(40.0))
        .child(
            div()
                .font_family(FONT_DISPLAY)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(16.0))
                .text_color(theme.bright)
                .child(title.to_string()),
        )
        .child(
            div()
                .max_w(px(340.0))
                .text_center()
                .text_size(px(13.0))
                .text_color(theme.dim)
                .child(body.to_string()),
        )
        .when_some(action, |d, el| d.child(div().mt(px(8.0)).child(el)))
        .into_any_element()
}
