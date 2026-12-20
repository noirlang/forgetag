//! Filter rail sidebar (Library kinds + Tags + sticky indexing status).

use crate::core::i18n::{t, t_fmt};
use crate::state::app_store::KindFilter;
use crate::ui::{
    assets::{icon, FONT_MONO},
    root::ForgetagApp,
};
use gpui::{div, prelude::*, px, AnyElement, Context, FontWeight, SharedString};

pub fn render_sidebar(
    app: &ForgetagApp,
    in_sheet: bool,
    cx: &mut Context<ForgetagApp>,
) -> AnyElement {
    let store = app.store.read(cx);
    let theme = store.theme;
    let locale = store.locale;
    let active_kind = store.kind;
    let counts = store.kind_counts();
    let tags = store.tag_counts();
    let selected_tags = store.selected_tags.clone();
    let waiting = store
        .indexing
        .as_ref()
        .map(|i| i.pending)
        .unwrap_or(store.snapshot.pending);

    let kinds = [
        (KindFilter::All, "kind.all", "library"),
        (KindFilter::File, "kind.file", "file"),
        (KindFilter::Folder, "kind.folder", "folder"),
        (KindFilter::Archive, "kind.archive", "archive"),
    ];

    let mut kind_list = div().flex().flex_col().gap(px(2.0));
    for (kind, label_key, icon_name) in kinds {
        let active = active_kind == kind;
        let count = counts.get(kind);
        let row_bg = if active {
            theme.accent_tint
        } else {
            gpui::transparent_black()
        };
        let text_color = if active { theme.bright } else { theme.fg };
        let icon_color = if active { theme.accent } else { theme.rail_dim };
        let count_color = if active { theme.accent } else { theme.rail_dim };

        kind_list = kind_list.child(
            div()
                .id(SharedString::from(format!("rail-kind-{label_key}")))
                .flex()
                .items_center()
                .gap(px(9.0))
                .w_full()
                .h(px(34.0))
                .px(px(9.0))
                .rounded(px(8.0))
                .bg(row_bg)
                .cursor_pointer()
                .when(!active, |d| d.hover(move |s| s.bg(theme.hover)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.store.update(cx, |s, cx| s.set_kind(kind, cx));
                }))
                .child(
                    div()
                        .w(px(18.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon(icon_name, 16.0, icon_color)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(px(14.0))
                        .when(active, |d| d.font_weight(FontWeight::SEMIBOLD))
                        .text_color(text_color)
                        .child(t(locale, label_key)),
                )
                .child(
                    div()
                        .font_family(FONT_MONO)
                        .text_size(px(11.0))
                        .text_color(count_color)
                        .child(count.to_string()),
                ),
        );
    }

    let mut tag_list = div().flex().flex_col().gap(px(1.0));
    for tag in &tags {
        let is_selected = selected_tags.iter().any(|t| t == &tag.name);
        let disabled = tag.count == 0 && !is_selected;
        let row_bg = if is_selected {
            theme.accent_tint
        } else {
            gpui::transparent_black()
        };
        let text_color = if is_selected { theme.bright } else { theme.fg };
        let icon_color = if is_selected {
            theme.accent
        } else {
            theme.rail_dim
        };
        let count_color = if is_selected {
            theme.accent
        } else {
            theme.rail_dim
        };
        let tag_name = tag.name.clone();

        tag_list = tag_list.child(
            div()
                .id(SharedString::from(format!("rail-tag-{}", tag.name)))
                .flex()
                .items_center()
                .gap(px(9.0))
                .w_full()
                .h(px(34.0))
                .px(px(9.0))
                .rounded(px(8.0))
                .bg(row_bg)
                .when(disabled, |d| d.opacity(0.45))
                .when(!disabled, |d| {
                    d.cursor_pointer()
                        .when(!is_selected, |d| d.hover(move |s| s.bg(theme.hover)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let name = tag_name.clone();
                            this.store.update(cx, |s, cx| s.toggle_tag(name, cx));
                        }))
                })
                .child(
                    div()
                        .w(px(18.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon("tag", 15.0, icon_color)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(px(14.0))
                        .when(is_selected, |d| d.font_weight(FontWeight::SEMIBOLD))
                        .text_color(text_color)
                        .child(tag.name.clone()),
                )
                .child(
                    div()
                        .font_family(FONT_MONO)
                        .text_size(px(11.0))
                        .text_color(count_color)
                        .child(tag.count.to_string()),
                ),
        );
    }

    div()
        .id("sidebar-scroll")
        .flex()
        .flex_col()
        .flex_1()
        .h_full()
        .overflow_y_scroll()
        .when(!in_sheet, |d| d.pt(px(78.0)))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(20.0))
                .min_h_full()
                .px(px(if in_sheet { 0.0 } else { 10.0 }))
                .pt(px(6.0))
                .pb(px(12.0))
                // Library group
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .px(px(9.0))
                                .text_size(px(12.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme.rail_dim)
                                .child(t(locale, "nav.library")),
                        )
                        .child(kind_list),
                )
                // Tags group
                .when(!tags.is_empty(), |d| {
                    d.child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .px(px(9.0))
                                    .text_size(px(12.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.rail_dim)
                                    .child(t(locale, "nav.tags")),
                            )
                            .child(tag_list),
                    )
                })
                // Indexing status strip
                .when(waiting > 0, |d| {
                    d.child(
                        div()
                            .mt_auto()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .px(px(9.0))
                            .py(px(8.0))
                            .rounded(px(8.0))
                            .bg(theme.raised)
                            .text_size(px(12.0))
                            .text_color(theme.fg)
                            .child(icon("refresh-cw", 13.0, theme.accent))
                            .child(
                                div()
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .child(t_fmt(
                                        locale,
                                        "index.running",
                                        &[("count", &waiting.to_string())],
                                    )),
                            ),
                    )
                }),
        )
        .into_any_element()
}
