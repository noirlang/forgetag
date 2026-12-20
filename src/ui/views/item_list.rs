//! Center results pane: header with count + tag filter chips, unreadable issue notice,
//! loading skeletons, empty states, and 54px result rows with solid Signal Green match proof.

use crate::core::i18n::{format_date, format_size, item_icon_name, plural, t};
use crate::ui::{
    assets::{icon, FONT_DISPLAY, FONT_MONO},
    components::{
        highlight::highlighted_text,
        widgets::{empty_state, kind_tile, skeleton},
    },
    root::ForgetagApp,
};
use gpui::{div, prelude::*, px, AnyElement, Context, FontWeight, SharedString};

pub fn render_item_list(
    app: &ForgetagApp,
    compact_inspector: bool,
    cx: &mut Context<ForgetagApp>,
) -> AnyElement {
    let store = app.store.read(cx);
    let theme = store.theme;
    let locale = store.locale;
    let loaded = store.loaded;
    let total = store.snapshot.items.len();
    let issues = store.snapshot.issues.clone();
    let query = store.query.clone();
    let selected_tags = store.selected_tags.clone();
    let has_filters = store.has_filters();
    let selected_id = store.selected_item().map(|i| i.id.clone());

    let visible: Vec<_> = store
        .visible_items()
        .into_iter()
        .map(|item| {
            let snippet = store.snippet_for(&item.id).map(str::to_string);
            (item.clone(), snippet)
        })
        .collect();

    let count_text = plural(locale, "list.count", visible.len(), &[]);

    let mut header = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.0))
        .min_h(px(34.0))
        .px(px(8.0))
        .pb(px(6.0))
        .child(
            div()
                .mr(px(6.0))
                .font_family(FONT_DISPLAY)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(15.0))
                .text_color(theme.bright)
                .child(count_text),
        );

    for tag in &selected_tags {
        let tag_clone = tag.clone();
        header = header.child(
            div()
                .flex()
                .items_center()
                .gap(px(2.0))
                .h(px(26.0))
                .pl(px(9.0))
                .pr(px(3.0))
                .rounded(px(999.0))
                .bg(theme.accent_tint)
                .text_size(px(12.0))
                .text_color(theme.bright)
                .child(tag.clone())
                .child(
                    div()
                        .id(SharedString::from(format!("chip-rm-{tag}")))
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(22.0))
                        .rounded(px(999.0))
                        .cursor_pointer()
                        .hover(move |s| s.bg(theme.hover))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let tag = tag_clone.clone();
                            this.store.update(cx, |s, cx| s.toggle_tag(tag, cx));
                        }))
                        .child(icon("x", 13.0, theme.bright)),
                ),
        );
    }

    if has_filters {
        header = header.child(
            div()
                .id("clear-filters-btn")
                .flex()
                .items_center()
                .h(px(28.0))
                .px(px(10.0))
                .rounded(px(8.0))
                .text_size(px(13.0))
                .text_color(theme.dim)
                .cursor_pointer()
                .hover(move |s| s.bg(theme.raised).text_color(theme.bright))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.clear_all_filters(cx);
                }))
                .child(t(locale, "list.clearFilters")),
        );
    }

    let body: AnyElement = if !loaded {
        div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .children((0..5).map(|_| skeleton(52.0, 11.0, theme)))
            .into_any_element()
    } else if visible.is_empty() {
        if total == 0 {
            let add_btn = div()
                .id("empty-add-btn")
                .flex()
                .items_center()
                .gap(px(6.0))
                .h(px(36.0))
                .px(px(14.0))
                .rounded(px(10.0))
                .bg(theme.accent)
                .text_color(theme.on_accent)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(13.0))
                .cursor_pointer()
                .hover(move |s| s.bg(theme.accent_hover))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.prompt_add_files(false, cx);
                }))
                .child(icon("plus", 15.0, theme.on_accent))
                .child(t(locale, "common.add"))
                .into_any_element();

            empty_state(
                t(locale, "empty.library.title"),
                t(locale, "empty.library.body"),
                Some(add_btn),
                theme,
            )
        } else {
            let clear_btn = div()
                .id("empty-clear-btn")
                .flex()
                .items_center()
                .h(px(36.0))
                .px(px(14.0))
                .rounded(px(10.0))
                .bg(theme.raised)
                .border_1()
                .border_color(theme.line)
                .text_color(theme.bright)
                .text_size(px(13.0))
                .cursor_pointer()
                .hover(move |s| s.bg(theme.hover))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.clear_all_filters(cx);
                }))
                .child(t(locale, "list.clearFilters"))
                .into_any_element();

            empty_state(
                t(locale, "empty.results.title"),
                t(locale, "empty.results.body"),
                Some(clear_btn),
                theme,
            )
        }
    } else {
        let mut list = div().flex().flex_col().gap(px(2.0));
        for (item, snippet) in visible {
            let is_selected = selected_id.as_deref() == Some(item.id.as_str());
            let row_bg = if is_selected {
                theme.selected
            } else {
                gpui::transparent_black()
            };
            let secondary_color = if is_selected { theme.fg } else { theme.dim };
            let id_for_click = item.id.clone();
            let icon_name = item_icon_name(&item);

            list = list.child(
                div()
                    .id(SharedString::from(format!("item-row-{}", item.id)))
                    .flex()
                    .items_center()
                    .gap(px(11.0))
                    .min_h(px(54.0))
                    .pl(px(8.0))
                    .pr(px(10.0))
                    .py(px(7.0))
                    .rounded(px(11.0))
                    .bg(row_bg)
                    .when(!is_selected, |d| d.hover(move |s| s.bg(theme.hover)))
                    .on_click(cx.listener(move |this, event: &gpui::ClickEvent, _, cx| {
                        let id = id_for_click.clone();
                        if event.click_count() >= 2 {
                            this.store.update(cx, |s, cx| s.reveal_item(id, cx));
                        } else {
                            this.store.update(cx, |s, cx| s.select_item(id, cx));
                            if compact_inspector {
                                this.inspector_sheet_open = true;
                                cx.notify();
                            }
                        }
                    }))
                    .child(kind_tile(icon_name, theme))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.0))
                            .gap(px(1.0))
                            .child(
                                div()
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .text_size(px(14.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.bright)
                                    .child(highlighted_text(&item.title, &query, theme)),
                            )
                            .when(!item.tags.is_empty(), |d| {
                                d.child(
                                    div()
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .text_ellipsis()
                                        .text_size(px(12.0))
                                        .text_color(secondary_color)
                                        .child(highlighted_text(&item.tags, &query, theme)),
                                )
                            })
                            .when_some(snippet, |d, snip| {
                                d.child(
                                    div()
                                        .mt(px(2.0))
                                        .text_size(px(12.0))
                                        .line_height(px(16.8))
                                        .text_color(theme.fg)
                                        .max_h(px(34.0))
                                        .overflow_hidden()
                                        .child(highlighted_text(&snip, &query, theme)),
                                )
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_end()
                            .flex_shrink_0()
                            .gap(px(1.0))
                            .font_family(FONT_MONO)
                            .text_size(px(11.0))
                            .text_color(secondary_color)
                            .child(format_date(&item.date, locale))
                            .when_some(item.size, |d, sz| d.child(format_size(sz, locale))),
                    ),
            );
        }
        list.into_any_element()
    };

    div()
        .id("results-scroll")
        .flex()
        .flex_col()
        .flex_1()
        .h_full()
        .overflow_y_scroll()
        .pt(px(78.0))
        .child(
            div()
                .flex()
                .flex_col()
                .min_h_full()
                .px(px(14.0))
                .pb(px(18.0))
                .child(header)
                .when(!issues.is_empty(), |d| {
                    let names = issues.join(", ");
                    let msg = plural(locale, "issues", issues.len(), &[("names", &names)]);
                    d.child(
                        div()
                            .mb(px(8.0))
                            .px(px(10.0))
                            .py(px(8.0))
                            .rounded(px(8.0))
                            .border_1()
                            .border_color(theme.yellow_border)
                            .bg(theme.yellow_bg)
                            .text_size(px(13.0))
                            .text_color(theme.bright)
                            .child(msg),
                    )
                })
                .child(body),
        )
        .into_any_element()
}
