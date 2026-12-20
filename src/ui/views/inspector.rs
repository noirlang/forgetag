//! Right inspector pane: fixed evidence priority matching DESIGN.md & inspector.tsx.

use crate::core::i18n::{format_date, format_size, item_icon_name, parse_tags, plural, t};
use crate::ui::{
    assets::{icon, FONT_DISPLAY, FONT_MONO},
    components::{
        highlight::highlighted_text,
        widgets::{kind_tile, pill, skeleton},
    },
    root::ForgetagApp,
};
use gpui::{
    div, img, prelude::*, px, AnyElement, ClipboardItem, Context, FontWeight, ImageSource,
    ObjectFit, SharedString,
};

pub fn render_inspector(
    app: &ForgetagApp,
    in_sheet: bool,
    compact_details: bool,
    cx: &mut Context<ForgetagApp>,
) -> AnyElement {
    let store = app.store.read(cx);
    let theme = store.theme;
    let locale = store.locale;
    let query = store.query.clone();
    let library_empty = store.snapshot.items.is_empty();
    let selected = store.selected_item().cloned();
    let preview_state = store.preview.clone();
    let doc_expanded = app.doc_text_expanded;

    let Some(item) = selected else {
        if library_empty {
            return div().flex_1().h_full().into_any_element();
        }
        return div()
            .flex()
            .flex_1()
            .h_full()
            .items_center()
            .justify_center()
            .p(px(24.0))
            .text_size(px(14.0))
            .text_color(theme.dim)
            .child(t(locale, "inspector.empty"))
            .into_any_element();
    };

    let preview = preview_state.as_ref().filter(|p| p.item_id == item.id);
    let prev_data = preview.and_then(|p| p.preview.as_ref());
    let prev_image = preview.and_then(|p| p.image.clone());
    let prev_error = preview.and_then(|p| p.error.clone());
    let prev_loading = preview.map(|p| p.loading).unwrap_or(false);

    let wants_image = prev_data.is_some_and(|p| {
        (p.preview_type == "image" || p.preview_type == "pdf") && !p.needs_pdf_tools
    });

    let icon_name = item_icon_name(&item);
    let tags = parse_tags(&item.tags);
    let kind_key = format!("kindOne.{}", item.kind);
    let label_width = if compact_details { 96.0 } else { 112.0 };

    let item_for_reveal = item.id.clone();
    let item_for_edit = item.clone();
    let item_for_trash = item.clone();
    let stored_path_copy = item.managed_path.clone();
    let source_path_copy = item.source.clone();

    let mut body = div()
        .flex()
        .flex_col()
        .gap(px(13.0))
        .px(px(if in_sheet { 0.0 } else { 14.0 }))
        .pt(px(2.0))
        .pb(px(20.0));

    // 1. Image / PDF preview frame
    if wants_image && prev_error.is_none() {
        let fallback_text = t(locale, "preview.imageError");
        body = body.child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .w_full()
                .h(px(240.0))
                .overflow_hidden()
                .rounded(px(11.0))
                .border_1()
                .border_color(theme.line)
                .bg(theme.sunk)
                .child(if let Some(image) = prev_image {
                    img(ImageSource::Render(image))
                        .id(SharedString::from(format!("preview-img-{}", item.id)))
                        .w_full()
                        .h(px(240.0))
                        .object_fit(ObjectFit::Contain)
                        .with_fallback(move || {
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .size_full()
                                .p(px(12.0))
                                .text_size(px(12.0))
                                .text_color(theme.dim)
                                .child(fallback_text)
                                .into_any_element()
                        })
                        .into_any_element()
                } else {
                    skeleton(240.0, 8.0, theme)
                }),
        );
    }

    // 2. Title + kind tile
    body = body.child(
        div()
            .flex()
            .items_center()
            .gap(px(10.0))
            .child(kind_tile(icon_name, theme))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .font_family(FONT_DISPLAY)
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(18.0))
                    .line_height(px(22.0))
                    .text_color(theme.bright)
                    .child(highlighted_text(&item.title, &query, theme)),
            ),
    );

    // 3. Actions: Show in folder + Edit + Trash
    body = body.child(
        div()
            .flex()
            .items_center()
            .gap(px(6.0))
            .child(
                div()
                    .id("inspector-reveal-btn")
                    .flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap(px(8.0))
                    .h(px(40.0))
                    .px(px(16.0))
                    .rounded(px(11.0))
                    .bg(theme.accent)
                    .text_color(theme.on_accent)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(14.0))
                    .cursor_pointer()
                    .hover(move |s| s.bg(theme.accent_hover))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let id = item_for_reveal.clone();
                        this.store.update(cx, |s, cx| s.reveal_item(id, cx));
                    }))
                    .child(icon("folder-open", 16.0, theme.on_accent))
                    .child(t(locale, "inspector.reveal")),
            )
            .child(
                div()
                    .id("inspector-edit-btn")
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(40.0))
                    .rounded(px(11.0))
                    .bg(theme.raised)
                    .border_1()
                    .border_color(theme.line)
                    .cursor_pointer()
                    .hover(move |s| s.bg(theme.hover))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_edit_dialog(item_for_edit.clone(), window, cx);
                    }))
                    .child(icon("pencil", 16.0, theme.bright)),
            )
            .child(
                div()
                    .id("inspector-trash-btn")
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(40.0))
                    .rounded(px(11.0))
                    .bg(theme.raised)
                    .border_1()
                    .border_color(theme.line)
                    .cursor_pointer()
                    .hover(move |s| s.bg(theme.hover))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.trashing_item = Some(item_for_trash.clone());
                        cx.notify();
                    }))
                    .child(icon("trash-2", 16.0, theme.bright)),
            ),
    );

    // 4. Status notes
    if item.index_state == "pending" {
        body = body.child(
            div()
                .text_size(px(12.0))
                .text_color(theme.dim)
                .child(t(locale, "inspector.indexing")),
        );
    }
    if item.index_error.is_some() {
        body = body.child(
            div()
                .text_size(px(12.0))
                .text_color(theme.yellow)
                .child(t(locale, "inspector.partial")),
        );
    }
    if let Some(err) = prev_error {
        body = body.child(div().text_size(px(12.0)).text_color(theme.dim).child(err));
    }
    if prev_data.is_some_and(|p| p.needs_pdf_tools) {
        body = body.child(
            div()
                .text_size(px(12.0))
                .text_color(theme.dim)
                .child(t(locale, "preview.needsPoppler")),
        );
    }

    // 5. Tag pills
    if !tags.is_empty() {
        body = body.child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(5.0))
                .children(tags.into_iter().map(|tag| {
                    pill(
                        div()
                            .child(highlighted_text(&tag, &query, theme))
                            .into_any_element(),
                        false,
                        theme,
                    )
                })),
        );
    }

    // 6. Notes
    if !item.description.is_empty() {
        body = body.child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(13.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.bright)
                        .child(t(locale, "inspector.notes")),
                )
                .child(
                    div()
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .text_color(theme.fg)
                        .child(highlighted_text(&item.description, &query, theme)),
                ),
        );
    }

    // Loading skeleton for preview content
    if prev_loading && prev_data.is_none() {
        body = body.child(skeleton(96.0, 8.0, theme));
    }

    // 7. Recognized text (OCR) - Reading style
    if let Some(prev) = prev_data {
        if !prev.ocr.is_empty() {
            body = body.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.bright)
                            .child(t(locale, "preview.ocr")),
                    )
                    .child(
                        div()
                            .id("ocr-text-well")
                            .max_h(px(280.0))
                            .overflow_y_scroll()
                            .p(px(10.0))
                            .rounded(px(8.0))
                            .border_1()
                            .border_color(theme.line)
                            .bg(theme.sunk)
                            .text_size(px(13.0))
                            .line_height(px(19.5))
                            .text_color(theme.fg)
                            .child(highlighted_text(&prev.ocr, &query, theme)),
                    ),
            );
        }

        // 8. Raw text contents (Mono style)
        if let Some(text) = &prev.text {
            let display_text = if prev.truncated {
                format!("{text}\n…")
            } else {
                text.clone()
            };
            body = body.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.bright)
                            .child(t(locale, "preview.contents")),
                    )
                    .child(
                        div()
                            .id("raw-text-well")
                            .max_h(px(280.0))
                            .overflow_y_scroll()
                            .p(px(10.0))
                            .rounded(px(8.0))
                            .border_1()
                            .border_color(theme.line)
                            .bg(theme.sunk)
                            .font_family(FONT_MONO)
                            .text_size(px(12.0))
                            .line_height(px(18.5))
                            .text_color(theme.fg)
                            .child(highlighted_text(&display_text, &query, theme)),
                    ),
            );
        }

        // 9. Archive / Folder listing
        if let Some(listing) = &prev.listing {
            if !listing.supported {
                body = body.child(
                    div()
                        .text_size(px(12.0))
                        .text_color(theme.dim)
                        .child(t(locale, "preview.unlisted")),
                );
            } else {
                let mut rows = div()
                    .id("listing-well")
                    .max_h(px(280.0))
                    .overflow_y_scroll()
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(theme.line)
                    .bg(theme.sunk)
                    .flex()
                    .flex_col();

                for (idx, entry) in listing.entries.iter().enumerate() {
                    rows = rows.child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(8.0))
                            .px(px(9.0))
                            .py(px(5.0))
                            .when(idx > 0, |d| d.border_t_1().border_color(theme.line))
                            .font_family(FONT_MONO)
                            .text_size(px(12.0))
                            .text_color(theme.fg)
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .child(entry.name.clone()),
                            )
                            .when(!entry.is_dir, |d| {
                                d.child(
                                    div()
                                        .flex_shrink_0()
                                        .text_size(px(11.0))
                                        .text_color(theme.dim)
                                        .child(format_size(entry.size, locale)),
                                )
                            }),
                    );
                }

                body =
                    body.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .flex()
                                    .items_baseline()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme.bright)
                                            .child(t(locale, "preview.contents")),
                                    )
                                    .child(div().text_size(px(12.0)).text_color(theme.dim).child(
                                        plural(locale, "preview.entries", listing.total, &[]),
                                    )),
                            )
                            .child(rows),
                    );
            }
        }

        // 10. Extracted document text disclosure
        if !prev.extracted.is_empty() {
            let chevron = if doc_expanded {
                "chevron-down"
            } else {
                "chevron-right"
            };
            body = body.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .id("doc-text-toggle")
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .cursor_pointer()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.bright)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.doc_text_expanded = !this.doc_text_expanded;
                                cx.notify();
                            }))
                            .child(icon(chevron, 14.0, theme.dim))
                            .child(t(locale, "preview.document")),
                    )
                    .when(doc_expanded, |d| {
                        d.child(
                            div()
                                .id("doc-text-well")
                                .max_h(px(280.0))
                                .overflow_y_scroll()
                                .p(px(10.0))
                                .rounded(px(8.0))
                                .border_1()
                                .border_color(theme.line)
                                .bg(theme.sunk)
                                .text_size(px(13.0))
                                .line_height(px(19.5))
                                .text_color(theme.fg)
                                .child(highlighted_text(&prev.extracted, &query, theme)),
                        )
                    }),
            );
        }
    }

    // 11. Details table
    let mut details = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .pt(px(12.0))
        .border_t_1()
        .border_color(theme.line)
        .child(detail_row(
            t(locale, "inspector.type"),
            div().child(t(locale, &kind_key)).into_any_element(),
            label_width,
            false,
            theme,
        ))
        .child(detail_row(
            t(locale, "inspector.added"),
            div()
                .child(format_date(&item.date, locale))
                .into_any_element(),
            label_width,
            false,
            theme,
        ));

    if let Some(sz) = item.size {
        details = details.child(detail_row(
            t(locale, "inspector.size"),
            div().child(format_size(sz, locale)).into_any_element(),
            label_width,
            false,
            theme,
        ));
    }

    details = details
        .child(detail_row(
            t(locale, "inspector.stored"),
            div()
                .id(SharedString::from("copy-stored-path"))
                .cursor_pointer()
                .hover(move |s| s.text_color(theme.bright))
                .on_click(cx.listener(move |_, _, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(stored_path_copy.clone()));
                }))
                .child(item.managed_path.clone())
                .into_any_element(),
            label_width,
            true,
            theme,
        ))
        .child(detail_row(
            t(locale, "inspector.source"),
            div()
                .id(SharedString::from("copy-source-path"))
                .cursor_pointer()
                .hover(move |s| s.text_color(theme.bright))
                .on_click(cx.listener(move |_, _, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(source_path_copy.clone()));
                }))
                .child(highlighted_text(&item.source, &query, theme))
                .into_any_element(),
            label_width,
            true,
            theme,
        ));

    body = body.child(details);

    div()
        .id("inspector-scroll")
        .flex()
        .flex_col()
        .flex_1()
        .h_full()
        .overflow_y_scroll()
        .when(!in_sheet, |d| d.pt(px(78.0)))
        .child(body)
        .into_any_element()
}

fn detail_row(
    label: &'static str,
    value: AnyElement,
    label_width: f32,
    mono: bool,
    theme: crate::ui::theme::Theme,
) -> AnyElement {
    div()
        .flex()
        .items_start()
        .gap(px(8.0))
        .child(
            div()
                .w(px(label_width))
                .flex_shrink_0()
                .text_size(px(12.0))
                .text_color(theme.dim)
                .child(label),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .when(mono, |d| {
                    d.font_family(FONT_MONO)
                        .text_size(px(11.0))
                        .line_height(px(16.5))
                })
                .when(!mono, |d| d.text_size(px(12.0)))
                .text_color(theme.fg)
                .child(value),
        )
        .into_any_element()
}
