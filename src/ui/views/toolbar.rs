//! Floating glass toolbar (The One Pane of Glass Rule from DESIGN.md).

use crate::core::{i18n::t, prefs::ThemePreference};
use crate::ui::{
    assets::{icon, logo_image, FONT_DISPLAY},
    components::widgets::kbd,
    root::ForgetagApp,
};
use gpui::{div, prelude::*, px, AnyElement, Context, FontWeight, MouseButton, Window};

pub fn render_toolbar(
    app: &mut ForgetagApp,
    compact_rail: bool,
    window: &mut Window,
    cx: &mut Context<ForgetagApp>,
) -> AnyElement {
    let store = app.store.read(cx);
    let theme = store.theme;
    let locale = store.locale;
    let query_non_empty = !store.query.is_empty();
    let theme_pref = store.prefs.theme;

    let search_focused = app.search_input.read(cx).focus_handle.is_focused(window);
    let search_border = if search_focused {
        theme.accent
    } else {
        theme.search_border
    };
    let search_icon_color = if search_focused {
        theme.accent
    } else {
        theme.dim
    };

    let theme_icon_name = match theme_pref {
        ThemePreference::System => "monitor",
        ThemePreference::Dark => "moon",
        ThemePreference::Light => "sun",
    };

    let add_menu_open = app.add_menu_open;

    div()
        .id("floating-toolbar")
        .absolute()
        .top(px(10.0))
        .left(px(12.0))
        .right(px(12.0))
        .h(px(56.0))
        .px(px(12.0))
        .pr(px(8.0))
        .rounded(px(22.0))
        .bg(theme.glass_bg)
        .border_1()
        .border_color(theme.glass_border)
        .shadow_md()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(if compact_rail { 8.0 } else { 16.0 }))
        // Leading: Filter button (narrow) + logo + wordmark
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(9.0))
                .flex_shrink_0()
                .when(compact_rail, |d| {
                    d.child(
                        div()
                            .id("toolbar-filters-btn")
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(34.0))
                            .rounded(px(10.0))
                            .cursor_pointer()
                            .hover(move |s| s.bg(theme.raised))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.filters_sheet_open = !this.filters_sheet_open;
                                this.add_menu_open = false;
                                cx.notify();
                            }))
                            .child(icon("list-filter", 17.0, theme.fg)),
                    )
                })
                .child(logo_image(28.0, 8.0))
                .when(!compact_rail, |d| {
                    d.child(
                        div()
                            .font_family(FONT_DISPLAY)
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(16.0))
                            .text_color(theme.bright)
                            .child("forgetag"),
                    )
                }),
        )
        // Center: 40px search well
        .child(
            div().flex().flex_1().justify_center().min_w(px(0.0)).child(
                div()
                    .id("search-well")
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .w_full()
                    .max_w(px(640.0))
                    .h(px(40.0))
                    .pl(px(12.0))
                    .pr(px(7.0))
                    .rounded(px(11.0))
                    .bg(theme.sunk)
                    .border_1()
                    .border_color(search_border)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| {
                            let fh = this.search_input.read(cx).focus_handle.clone();
                            window.focus(&fh, cx);
                        }),
                    )
                    .child(icon("search", 16.0, search_icon_color))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .h_full()
                            .child(app.search_input.clone()),
                    )
                    .when(query_non_empty, |d| {
                        d.child(
                            div()
                                .id("search-clear-btn")
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(px(26.0))
                                .rounded(px(7.0))
                                .cursor_pointer()
                                .hover(move |s| s.bg(theme.raised))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.clear_search(cx);
                                }))
                                .child(icon("x", 14.0, theme.dim)),
                        )
                    })
                    .when(!query_non_empty && !search_focused && !compact_rail, |d| {
                        d.child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(3.0))
                                .flex_shrink_0()
                                .child(kbd("Ctrl", theme))
                                .child(kbd("F", theme)),
                        )
                    }),
            ),
        )
        // Trailing: Add + Command Palette + Theme + Settings
        .child(
            div()
                .relative()
                .flex()
                .items_center()
                .gap(px(4.0))
                .flex_shrink_0()
                .child(
                    div()
                        .id("toolbar-add-btn")
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(6.0))
                        .h(px(32.0))
                        .px(px(if compact_rail { 9.0 } else { 12.0 }))
                        .rounded(px(8.0))
                        .bg(theme.accent)
                        .text_color(theme.on_accent)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(13.0))
                        .cursor_pointer()
                        .hover(move |s| s.bg(theme.accent_hover))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.add_menu_open = !this.add_menu_open;
                            cx.notify();
                        }))
                        .child(icon("plus", 16.0, theme.on_accent))
                        .when(!compact_rail, |d| d.child(t(locale, "common.add"))),
                )
                .child(
                    div()
                        .id("toolbar-palette-btn")
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(34.0))
                        .rounded(px(10.0))
                        .cursor_pointer()
                        .hover(move |s| s.bg(theme.raised))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.add_menu_open = false;
                            this.open_palette(window, cx);
                        }))
                        .child(icon("square-slash", 17.0, theme.dim)),
                )
                .child(
                    div()
                        .id("toolbar-theme-btn")
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(34.0))
                        .rounded(px(10.0))
                        .cursor_pointer()
                        .hover(move |s| s.bg(theme.raised))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.add_menu_open = false;
                            this.store.update(cx, |s, cx| s.cycle_theme(cx));
                            this.sync_input_colors(cx);
                        }))
                        .child(icon(theme_icon_name, 17.0, theme.dim)),
                )
                .child(
                    div()
                        .id("toolbar-settings-btn")
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(34.0))
                        .rounded(px(10.0))
                        .cursor_pointer()
                        .hover(move |s| s.bg(theme.raised))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.add_menu_open = false;
                            this.open_settings(cx);
                        }))
                        .child(icon("settings", 17.0, theme.dim)),
                )
                // Add dropdown popover
                .when(add_menu_open, |d| {
                    d.child(
                        div()
                            .id("add-menu-popover")
                            .absolute()
                            .top(px(42.0))
                            .right(px(96.0))
                            .w(px(176.0))
                            .p(px(5.0))
                            .rounded(px(14.0))
                            .bg(theme.glass_strong_bg)
                            .border_1()
                            .border_color(theme.glass_border)
                            .shadow_lg()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(add_menu_item(
                                "menu-add-file",
                                "file-plus-2",
                                t(locale, "add.file"),
                                theme,
                                cx.listener(|this, _, _, cx| {
                                    this.add_menu_open = false;
                                    this.prompt_add_files(false, cx);
                                }),
                            ))
                            .child(add_menu_item(
                                "menu-add-folder",
                                "folder-plus",
                                t(locale, "add.folder"),
                                theme,
                                cx.listener(|this, _, _, cx| {
                                    this.add_menu_open = false;
                                    this.prompt_add_folder(cx);
                                }),
                            ))
                            .child(add_menu_item(
                                "menu-add-archive",
                                "archive",
                                t(locale, "add.archive"),
                                theme,
                                cx.listener(|this, _, _, cx| {
                                    this.add_menu_open = false;
                                    this.prompt_add_files(true, cx);
                                }),
                            )),
                    )
                }),
        )
        .into_any_element()
}

fn add_menu_item(
    id: &'static str,
    icon_name: &'static str,
    label: &'static str,
    theme: crate::ui::theme::Theme,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> AnyElement {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(9.0))
        .h(px(34.0))
        .px(px(10.0))
        .rounded(px(9.0))
        .text_size(px(13.0))
        .text_color(theme.bright)
        .cursor_pointer()
        .hover(move |s| s.bg(theme.raised))
        .on_click(on_click)
        .child(icon(icon_name, 16.0, theme.fg))
        .child(label)
        .into_any_element()
}
