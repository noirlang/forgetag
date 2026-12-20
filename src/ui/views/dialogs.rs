//! All transient glass overlays: AddDialog, EditDialog, TrashDialog, SettingsDialog,
//! CommandPalette, right-side Sheet, TransferDock, DropVeil, and ToastStack.

use crate::core::{
    i18n::{file_name_from_path, format_size, language_name, plural, t, t_fmt},
    prefs::{LocalePreference, ThemePreference},
    update::{UpdateStatus, CREATOR_URL, UPDATE_REPO_URL},
};
use crate::state::app_store::{AddMode, ImportBusy, ToastTone};
use crate::ui::{
    assets::{icon, logo_image, FONT_DISPLAY, FONT_MONO},
    components::widgets::{checkbox_control, empty_state, pill, progress_bar, switch_control},
    root::{ForgetagApp, SettingsTab},
    theme::Theme,
};
use gpui::{
    div, prelude::*, px, AnyElement, Context, FontWeight, MouseButton, SharedString, Window,
};

#[allow(clippy::too_many_arguments)]
fn modal_shell(
    id: &'static str,
    title: String,
    description: Option<String>,
    width: f32,
    theme: Theme,
    on_close: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
    body: AnyElement,
    footer: Option<AnyElement>,
) -> AnyElement {
    let on_scrim_close = std::rc::Rc::new(on_close);
    let on_btn_close = on_scrim_close.clone();

    div()
        .id(SharedString::from(format!("scrim-{id}")))
        .absolute()
        .inset_0()
        .bg(theme.scrim)
        .flex()
        .items_center()
        .justify_center()
        .p(px(20.0))
        .on_click(move |ev, w, cx| (on_scrim_close)(ev, w, cx))
        .child(
            div()
                .id(SharedString::from(format!("dialog-{id}")))
                .w(px(width))
                .max_w_full()
                .max_h(px(720.0))
                .rounded(px(20.0))
                .bg(theme.glass_strong_bg)
                .border_1()
                .border_color(theme.glass_border)
                .shadow_lg()
                .flex()
                .flex_col()
                .overflow_hidden()
                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                })
                .on_click(|_, _, cx| {
                    cx.stop_propagation();
                })
                // Header
                .child(
                    div()
                        .flex()
                        .items_start()
                        .justify_between()
                        .gap(px(12.0))
                        .px(px(20.0))
                        .pt(px(18.0))
                        .pb(px(12.0))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(3.0))
                                .child(
                                    div()
                                        .font_family(FONT_DISPLAY)
                                        .font_weight(FontWeight::BOLD)
                                        .text_size(px(17.0))
                                        .text_color(theme.bright)
                                        .child(title),
                                )
                                .when_some(description, |d, desc| {
                                    d.child(
                                        div().text_size(px(13.0)).text_color(theme.dim).child(desc),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .id(SharedString::from(format!("close-{id}")))
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(px(28.0))
                                .rounded(px(8.0))
                                .cursor_pointer()
                                .hover(move |s| s.bg(theme.raised))
                                .on_click(move |ev, w, cx| (on_btn_close)(ev, w, cx))
                                .child(icon("x", 15.0, theme.dim)),
                        ),
                )
                // Body
                .child(
                    div()
                        .id(SharedString::from(format!("body-{id}")))
                        .flex_1()
                        .overflow_y_scroll()
                        .px(px(20.0))
                        .pb(px(16.0))
                        .child(body),
                )
                // Footer
                .when_some(footer, |d, f| {
                    d.child(
                        div()
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap(px(8.0))
                            .px(px(20.0))
                            .py(px(14.0))
                            .border_t_1()
                            .border_color(theme.line)
                            .child(f),
                    )
                }),
        )
        .into_any_element()
}

fn form_field(
    label: &'static str,
    hint: Option<&'static str>,
    error: Option<&str>,
    multiline: bool,
    theme: Theme,
    input: gpui::Entity<crate::ui::components::text_input::TextInput>,
) -> AnyElement {
    let border = if error.is_some() {
        theme.red
    } else {
        theme.line
    };
    div()
        .flex()
        .flex_col()
        .gap(px(5.0))
        .w_full()
        .child(
            div()
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.bright)
                .child(label),
        )
        .child(
            div()
                .w_full()
                .when(!multiline, |d| d.h(px(38.0)).px(px(11.0)))
                .when(multiline, |d| d.min_h(px(82.0)).p(px(10.0)))
                .rounded(px(10.0))
                .bg(theme.sunk)
                .border_1()
                .border_color(border)
                .child(input),
        )
        .when_some(error, |d, err| {
            d.child(
                div()
                    .text_size(px(12.0))
                    .text_color(theme.red)
                    .child(err.to_string()),
            )
        })
        .when(error.is_none(), |d| {
            d.when_some(hint, |d, h| {
                d.child(div().text_size(px(12.0)).text_color(theme.dim).child(h))
            })
        })
        .into_any_element()
}

pub fn render_add_dialog(app: &ForgetagApp, cx: &mut Context<ForgetagApp>) -> Option<AnyElement> {
    let store = app.store.read(cx);
    let draft = store.import_draft.clone()?;
    let duplicates = store.import_duplicates.clone();
    let busy = store.import_busy.clone();
    let theme = store.theme;
    let locale = store.locale;

    let count = draft.sources.len();
    let single = count == 1;
    let all_duplicates = count > 0 && duplicates.len() >= count;
    let working = busy.is_some();

    let busy_label = match &busy {
        Some(ImportBusy::Checking) => Some(t(locale, "add.checking").to_string()),
        Some(ImportBusy::Copying { current, total }) => Some(t_fmt(
            locale,
            "add.copying",
            &[
                ("current", &current.to_string()),
                ("total", &total.to_string()),
            ],
        )),
        None => None,
    };

    let title = if count > 1 {
        t_fmt(locale, "add.titleMany", &[("count", &count.to_string())])
    } else {
        t(locale, "add.title").to_string()
    };

    let mut source_rows = div()
        .id("add-source-list")
        .flex()
        .flex_col()
        .gap(px(2.0))
        .w_full()
        .max_h(px(172.0))
        .overflow_y_scroll()
        .rounded(px(8.0))
        .bg(theme.hover)
        .p(px(3.0));

    for src in &draft.sources {
        let is_dup = duplicates.iter().any(|d| d.source == src.source);
        let badge_text = if is_dup {
            t(locale, "add.exists")
        } else {
            let key = format!("kindOne.{}", src.kind);
            t(locale, &key)
        };
        let fname = file_name_from_path(&src.source).to_string();
        let path_clone = src.source.clone();

        source_rows = source_rows.child(
            div()
                .flex()
                .items_center()
                .gap(px(9.0))
                .min_h(px(36.0))
                .px(px(8.0))
                .py(px(3.0))
                .child(div().w(px(82.0)).flex_shrink_0().child(pill(
                    div().child(badge_text).into_any_element(),
                    is_dup,
                    theme,
                )))
                .child(
                    div()
                        .w(px(160.0))
                        .flex_shrink_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(px(13.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.bright)
                        .child(fname),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .font_family(FONT_MONO)
                        .text_size(px(11.0))
                        .text_color(theme.dim)
                        .child(src.source.clone()),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("rm-src-{}", src.source)))
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(26.0))
                        .rounded(px(7.0))
                        .when(!working, |d| {
                            d.cursor_pointer()
                                .hover(move |s| s.bg(theme.raised))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let p = path_clone.clone();
                                    this.store
                                        .update(cx, |s, cx| s.remove_import_source(&p, cx));
                                }))
                        })
                        .child(icon("x", 14.0, theme.dim)),
                ),
        );
    }

    let mut form = div().flex().flex_col().gap(px(12.0));
    if single {
        form = form.child(
            div()
                .flex()
                .gap(px(12.0))
                .child(div().flex_1().child(form_field(
                    t(locale, "field.title"),
                    None,
                    None,
                    false,
                    theme,
                    app.form_title.clone(),
                )))
                .child(div().flex_1().child(form_field(
                    t(locale, "field.date"),
                    None,
                    None,
                    false,
                    theme,
                    app.form_date.clone(),
                ))),
        );
    } else {
        form = form.child(form_field(
            t(locale, "field.date"),
            None,
            None,
            false,
            theme,
            app.form_date.clone(),
        ));
    }

    form = form
        .child(form_field(
            t(locale, "field.tags"),
            Some(t(locale, "field.tagsHint")),
            None,
            false,
            theme,
            app.form_tags.clone(),
        ))
        .child(form_field(
            t(locale, "field.notes"),
            None,
            None,
            true,
            theme,
            app.form_notes.clone(),
        ));

    let body = div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(6.0))
                .child(source_rows)
                .child(
                    div()
                        .id("add-more-btn")
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .h(px(30.0))
                        .px(px(10.0))
                        .rounded(px(8.0))
                        .text_size(px(13.0))
                        .text_color(theme.dim)
                        .when(!working, |d| {
                            d.cursor_pointer()
                                .hover(move |s| s.bg(theme.raised).text_color(theme.bright))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.prompt_add_files(false, cx);
                                }))
                        })
                        .child(icon("file-plus-2", 15.0, theme.dim))
                        .child(t(locale, "add.more")),
                ),
        )
        .child(form)
        .when(!duplicates.is_empty(), |d| {
            let names = duplicates
                .iter()
                .map(|dup| format!("{}: {}", file_name_from_path(&dup.source), dup.title))
                .collect::<Vec<_>>()
                .join(", ");
            d.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .px(px(11.0))
                    .py(px(9.0))
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(theme.yellow_border)
                    .bg(theme.yellow_bg)
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.bright)
                            .child(plural(locale, "add.duplicate", duplicates.len(), &[])),
                    )
                    .child(div().text_size(px(12.0)).text_color(theme.fg).child(names)),
            )
        })
        .into_any_element();

    let mut footer_row = div().flex().items_center().gap(px(8.0)).child(
        div()
            .id("add-cancel-btn")
            .flex()
            .items_center()
            .h(px(36.0))
            .px(px(14.0))
            .rounded(px(10.0))
            .text_size(px(13.0))
            .text_color(theme.dim)
            .when(!working, |d| {
                d.cursor_pointer()
                    .hover(move |s| s.bg(theme.raised).text_color(theme.bright))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.store.update(cx, |s, cx| s.cancel_import(cx));
                    }))
            })
            .child(t(locale, "common.cancel")),
    );

    if !duplicates.is_empty() {
        let anyway_label = if all_duplicates {
            busy_label
                .clone()
                .unwrap_or_else(|| t(locale, "add.anyway").to_string())
        } else {
            t(locale, "add.anyway").to_string()
        };
        footer_row = footer_row.child(
            div()
                .id("add-anyway-btn")
                .flex()
                .items_center()
                .h(px(36.0))
                .px(px(14.0))
                .rounded(px(10.0))
                .bg(theme.raised)
                .border_1()
                .border_color(theme.line)
                .text_size(px(13.0))
                .text_color(theme.bright)
                .when(!working, |d| {
                    d.cursor_pointer()
                        .hover(move |s| s.bg(theme.hover))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.submit_import(AddMode::All, cx);
                        }))
                })
                .child(anyway_label),
        );
        if !all_duplicates {
            let skip_label = busy_label.unwrap_or_else(|| t(locale, "add.skip").to_string());
            footer_row = footer_row.child(
                div()
                    .id("add-skip-btn")
                    .flex()
                    .items_center()
                    .h(px(36.0))
                    .px(px(16.0))
                    .rounded(px(10.0))
                    .bg(theme.accent)
                    .text_color(theme.on_accent)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(13.0))
                    .when(!working, |d| {
                        d.cursor_pointer()
                            .hover(move |s| s.bg(theme.accent_hover))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.submit_import(AddMode::Skip, cx);
                            }))
                    })
                    .child(skip_label),
            );
        }
    } else {
        let confirm_label = busy_label.unwrap_or_else(|| t(locale, "add.confirm").to_string());
        footer_row = footer_row.child(
            div()
                .id("add-confirm-btn")
                .flex()
                .items_center()
                .h(px(36.0))
                .px(px(16.0))
                .rounded(px(10.0))
                .bg(theme.accent)
                .text_color(theme.on_accent)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(13.0))
                .when(!working, |d| {
                    d.cursor_pointer()
                        .hover(move |s| s.bg(theme.accent_hover))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.submit_import(AddMode::Check, cx);
                        }))
                })
                .child(confirm_label),
        );
    }

    Some(modal_shell(
        "add",
        title,
        Some(t(locale, "add.dropHint").to_string()),
        560.0,
        theme,
        cx.listener(|this, _, _, cx| {
            this.store.update(cx, |s, cx| s.cancel_import(cx));
        }),
        body,
        Some(footer_row.into_any_element()),
    ))
}

pub fn render_edit_dialog(app: &ForgetagApp, cx: &mut Context<ForgetagApp>) -> Option<AnyElement> {
    let _item = app.editing_item.as_ref()?;
    let store = app.store.read(cx);
    let theme = store.theme;
    let locale = store.locale;
    let title_err = app.edit_title_error.as_deref();
    let saving = app.edit_saving;

    let body = div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .flex()
                .gap(px(12.0))
                .child(div().flex_1().child(form_field(
                    t(locale, "field.title"),
                    None,
                    title_err,
                    false,
                    theme,
                    app.form_title.clone(),
                )))
                .child(div().flex_1().child(form_field(
                    t(locale, "field.date"),
                    None,
                    None,
                    false,
                    theme,
                    app.form_date.clone(),
                ))),
        )
        .child(form_field(
            t(locale, "field.tags"),
            Some(t(locale, "field.tagsHint")),
            None,
            false,
            theme,
            app.form_tags.clone(),
        ))
        .child(form_field(
            t(locale, "field.notes"),
            None,
            None,
            true,
            theme,
            app.form_notes.clone(),
        ))
        .into_any_element();

    let footer = div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .id("edit-cancel-btn")
                .flex()
                .items_center()
                .h(px(36.0))
                .px(px(14.0))
                .rounded(px(10.0))
                .text_size(px(13.0))
                .text_color(theme.dim)
                .cursor_pointer()
                .hover(move |s| s.bg(theme.raised).text_color(theme.bright))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.editing_item = None;
                    this.edit_title_error = None;
                    cx.notify();
                }))
                .child(t(locale, "common.cancel")),
        )
        .child(
            div()
                .id("edit-save-btn")
                .flex()
                .items_center()
                .h(px(36.0))
                .px(px(16.0))
                .rounded(px(10.0))
                .bg(theme.accent)
                .text_color(theme.on_accent)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(13.0))
                .when(!saving, |d| {
                    d.cursor_pointer()
                        .hover(move |s| s.bg(theme.accent_hover))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.submit_edit(cx);
                        }))
                })
                .child(t(locale, "common.save")),
        )
        .into_any_element();

    Some(modal_shell(
        "edit",
        t(locale, "edit.title").to_string(),
        None,
        540.0,
        theme,
        cx.listener(|this, _, _, cx| {
            this.editing_item = None;
            this.edit_title_error = None;
            cx.notify();
        }),
        body,
        Some(footer),
    ))
}

pub fn render_trash_dialog(app: &ForgetagApp, cx: &mut Context<ForgetagApp>) -> Option<AnyElement> {
    let item = app.trashing_item.as_ref()?;
    let store = app.store.read(cx);
    let theme = store.theme;
    let locale = store.locale;
    let busy = app.trash_busy;

    let body = div()
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(theme.fg)
        .child(t_fmt(locale, "trash.body", &[("title", &item.title)]))
        .into_any_element();

    let footer = div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .id("trash-cancel-btn")
                .flex()
                .items_center()
                .h(px(36.0))
                .px(px(14.0))
                .rounded(px(10.0))
                .text_size(px(13.0))
                .text_color(theme.dim)
                .cursor_pointer()
                .hover(move |s| s.bg(theme.raised).text_color(theme.bright))
                .on_click(cx.listener(|this, _, _, cx| {
                    if !this.trash_busy {
                        this.trashing_item = None;
                        cx.notify();
                    }
                }))
                .child(t(locale, "common.cancel")),
        )
        .child(
            div()
                .id("trash-confirm-btn")
                .flex()
                .items_center()
                .h(px(36.0))
                .px(px(16.0))
                .rounded(px(10.0))
                .bg(theme.red)
                .text_color(theme.on_accent)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(13.0))
                .when(!busy, |d| {
                    d.cursor_pointer().on_click(cx.listener(|this, _, _, cx| {
                        this.confirm_trash(cx);
                    }))
                })
                .child(t(locale, "trash.confirm")),
        )
        .into_any_element();

    Some(modal_shell(
        "trash",
        t(locale, "trash.title").to_string(),
        None,
        440.0,
        theme,
        cx.listener(|this, _, _, cx| {
            if !this.trash_busy {
                this.trashing_item = None;
                cx.notify();
            }
        }),
        body,
        Some(footer),
    ))
}

pub fn render_settings_dialog(
    app: &ForgetagApp,
    cx: &mut Context<ForgetagApp>,
) -> Option<AnyElement> {
    if !app.settings_open {
        return None;
    }
    let store = app.store.read(cx);
    let theme = store.theme;
    let locale = store.locale;
    let theme_pref = store.prefs.theme;
    let locale_pref = store.prefs.locale;
    let ocr = store.ocr_settings.clone();
    let pending = store
        .indexing
        .as_ref()
        .map(|i| i.pending)
        .unwrap_or(store.snapshot.pending);
    let transferring = store.transferring;
    let update = store.update_status.clone();
    let active_tab = app.settings_tab;

    let tabs = [
        (SettingsTab::General, "settings.general"),
        (SettingsTab::Ocr, "settings.ocr"),
        (SettingsTab::Backup, "settings.backup"),
        (SettingsTab::About, "settings.about"),
    ];

    let mut tab_bar = div()
        .flex()
        .items_center()
        .gap(px(18.0))
        .border_b_1()
        .border_color(theme.line)
        .mb(px(16.0));

    for (tab, key) in tabs {
        let active = active_tab == tab;
        tab_bar = tab_bar.child(
            div()
                .id(SharedString::from(format!("settings-tab-{key}")))
                .pb(px(10.0))
                .border_b_2()
                .border_color(if active {
                    theme.accent
                } else {
                    gpui::transparent_black()
                })
                .text_size(px(13.0))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if active { theme.bright } else { theme.dim })
                .cursor_pointer()
                .hover(move |s| s.text_color(theme.bright))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.settings_tab = tab;
                    if tab == SettingsTab::Ocr {
                        this.store.update(cx, |s, cx| s.load_ocr_settings(cx));
                    }
                    cx.notify();
                }))
                .child(t(locale, key)),
        );
    }

    let tab_content: AnyElement = match active_tab {
        SettingsTab::General => div()
            .flex()
            .flex_col()
            .rounded(px(14.0))
            .border_1()
            .border_color(theme.line)
            .bg(theme.surface)
            .overflow_hidden()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(px(14.0))
                    .py(px(12.0))
                    .border_b_1()
                    .border_color(theme.line)
                    .child(
                        div()
                            .text_size(px(14.0))
                            .text_color(theme.bright)
                            .child(t(locale, "settings.theme")),
                    )
                    .child(segmented_theme(theme_pref, theme, locale, cx)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(px(14.0))
                    .py(px(12.0))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .text_color(theme.bright)
                            .child(t(locale, "settings.language")),
                    )
                    .child(segmented_locale(locale_pref, theme, locale, cx)),
            )
            .into_any_element(),

        SettingsTab::Ocr => {
            if let Some(settings) = ocr {
                if settings.available {
                    let selected_clone = settings.selected.clone();
                    let next_enabled = !settings.enabled;
                    let mut interactive_stack = div().flex().flex_col().gap(px(14.0));
                    let footer_text_2 = match &settings.version {
                        Some(v) => format!("{} {v}", t(locale, "ocr.description")),
                        None => t(locale, "ocr.description").to_string(),
                    };
                    interactive_stack = interactive_stack.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .id("ocr-auto-row")
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .px(px(14.0))
                                    .py(px(12.0))
                                    .rounded(px(14.0))
                                    .border_1()
                                    .border_color(theme.line)
                                    .bg(theme.surface)
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        let sel = selected_clone.clone();
                                        this.store.update(cx, |s, cx| {
                                            s.apply_ocr_settings(next_enabled, sel, cx);
                                        });
                                    }))
                                    .child(
                                        div()
                                            .text_size(px(14.0))
                                            .text_color(theme.bright)
                                            .child(t(locale, "ocr.auto")),
                                    )
                                    .child(switch_control(
                                        "ocr-switch-visual",
                                        settings.enabled,
                                        theme,
                                        || {},
                                    )),
                            )
                            .child(
                                div()
                                    .px(px(4.0))
                                    .text_size(px(12.0))
                                    .text_color(theme.dim)
                                    .child(footer_text_2),
                            ),
                    );

                    if !settings.languages.is_empty() {
                        let mut grid = div().flex().flex_wrap().gap(px(12.0));
                        for lang in &settings.languages {
                            let checked = settings.selected.contains(lang);
                            let disabled =
                                !settings.enabled || (checked && settings.selected.len() == 1);
                            let label = language_name(locale, lang).to_string();
                            let lang_code = lang.clone();
                            let current_selected = settings.selected.clone();
                            let enabled_flag = settings.enabled;

                            grid = grid.child(
                                div()
                                    .id(SharedString::from(format!("ocr-lang-{lang}")))
                                    .w(px(155.0))
                                    .when(!disabled, |d| {
                                        d.cursor_pointer().on_click(cx.listener(
                                            move |this, _, _, cx| {
                                                let mut next_sel = current_selected.clone();
                                                if checked {
                                                    next_sel.retain(|l| l != &lang_code);
                                                } else {
                                                    next_sel.push(lang_code.clone());
                                                }
                                                this.store.update(cx, |s, cx| {
                                                    s.apply_ocr_settings(
                                                        enabled_flag,
                                                        next_sel,
                                                        cx,
                                                    );
                                                });
                                            },
                                        ))
                                    })
                                    .child(checkbox_control(
                                        format!("ocr-cb-{lang}"),
                                        label,
                                        checked,
                                        disabled,
                                        theme,
                                        || {},
                                    )),
                            );
                        }

                        interactive_stack = interactive_stack.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme.bright)
                                        .child(t(locale, "ocr.languages")),
                                )
                                .child(grid),
                        );
                    }

                    if !settings.pdf_tools {
                        interactive_stack = interactive_stack.child(
                            div()
                                .text_size(px(13.0))
                                .text_color(theme.dim)
                                .child(t(locale, "ocr.pdfMissing")),
                        );
                    }

                    let hint = if pending > 0 {
                        t_fmt(locale, "ocr.pending", &[("count", &pending.to_string())])
                    } else {
                        t(locale, "ocr.reindexHint").to_string()
                    };
                    interactive_stack = interactive_stack.child(settings_action_card(
                        "settings-reindex-btn",
                        t(locale, "ocr.reindex"),
                        hint,
                        "refresh-cw",
                        t(locale, "ocr.reindex"),
                        false,
                        false,
                        theme,
                        cx.listener(|this, _, _, cx| {
                            this.store.update(cx, |s, cx| s.reindex_library(cx));
                        }),
                    ));
                    interactive_stack.into_any_element()
                } else {
                    let hint = if pending > 0 {
                        t_fmt(locale, "ocr.pending", &[("count", &pending.to_string())])
                    } else {
                        t(locale, "ocr.reindexHint").to_string()
                    };
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(14.0))
                        .child(empty_state(
                            t(locale, "ocr.missing.title"),
                            t(locale, "ocr.missing.body"),
                            None,
                            theme,
                        ))
                        .child(settings_action_card(
                            "settings-reindex-btn-missing",
                            t(locale, "ocr.reindex"),
                            hint,
                            "refresh-cw",
                            t(locale, "ocr.reindex"),
                            false,
                            false,
                            theme,
                            cx.listener(|this, _, _, cx| {
                                this.store.update(cx, |s, cx| s.reindex_library(cx));
                            }),
                        ))
                        .into_any_element()
                }
            } else {
                div()
                    .text_size(px(13.0))
                    .text_color(theme.dim)
                    .child(t(locale, "ocr.checking"))
                    .into_any_element()
            }
        }

        SettingsTab::Backup => div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(
                div()
                    .text_size(px(13.0))
                    .text_color(theme.dim)
                    .child(t(locale, "backup.description")),
            )
            .child(settings_action_card(
                "settings-export-btn",
                t(locale, "backup.export"),
                t(locale, "backup.exportHint").to_string(),
                "download",
                t(locale, "backup.export"),
                true,
                transferring,
                theme,
                cx.listener(|this, _, _, cx| {
                    this.prompt_export_library(cx);
                }),
            ))
            .child(settings_action_card(
                "settings-import-btn",
                t(locale, "backup.import"),
                t(locale, "backup.importHint").to_string(),
                "upload",
                t(locale, "backup.import"),
                false,
                transferring,
                theme,
                cx.listener(|this, _, _, cx| {
                    this.prompt_import_library(cx);
                }),
            ))
            .into_any_element(),

        SettingsTab::About => {
            let version = env!("CARGO_PKG_VERSION");
            let checking = matches!(update, UpdateStatus::Checking);
            let mut actions = div().flex().flex_wrap().gap(px(6.0)).child(
                div()
                    .id("about-check-update-btn")
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .h(px(36.0))
                    .px(px(14.0))
                    .rounded(px(10.0))
                    .bg(theme.raised)
                    .border_1()
                    .border_color(theme.line)
                    .text_size(px(13.0))
                    .text_color(theme.bright)
                    .when(!checking, |d| {
                        d.cursor_pointer()
                            .hover(move |s| s.bg(theme.hover))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.store.update(cx, |s, cx| s.check_updates(cx));
                            }))
                    })
                    .child(icon("refresh-cw", 15.0, theme.bright))
                    .child(if checking {
                        t(locale, "about.checking")
                    } else {
                        t(locale, "about.check")
                    }),
            );

            if let UpdateStatus::Available {
                version: ver, url, ..
            } = &update
            {
                let url_clone = url.clone();
                actions = actions.child(
                    div()
                        .id("about-download-btn")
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
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let u = url_clone.clone();
                            this.store.update(cx, |s, cx| s.open_external_url(u, cx));
                        }))
                        .child(t_fmt(locale, "about.download", &[("version", ver)]))
                        .child(icon("external-link", 14.0, theme.on_accent)),
                );
            }

            actions = actions
                .child(
                    div()
                        .id("about-repo-btn")
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .h(px(36.0))
                        .px(px(12.0))
                        .rounded(px(10.0))
                        .text_size(px(13.0))
                        .text_color(theme.dim)
                        .cursor_pointer()
                        .hover(move |s| s.bg(theme.raised).text_color(theme.bright))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.store.update(cx, |s, cx| {
                                s.open_external_url(UPDATE_REPO_URL.to_string(), cx);
                            });
                        }))
                        .child(icon("github", 15.0, theme.dim))
                        .child(t(locale, "about.repository")),
                )
                .child(
                    div()
                        .id("about-creator-btn")
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .h(px(36.0))
                        .px(px(12.0))
                        .rounded(px(10.0))
                        .text_size(px(13.0))
                        .text_color(theme.dim)
                        .cursor_pointer()
                        .hover(move |s| s.bg(theme.raised).text_color(theme.bright))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.store.update(cx, |s, cx| {
                                s.open_external_url(CREATOR_URL.to_string(), cx);
                            });
                        }))
                        .child(t(locale, "about.creator"))
                        .child(icon("external-link", 14.0, theme.dim)),
                );

            let status_note = match &update {
                UpdateStatus::Latest { .. } => {
                    Some((t(locale, "about.latest").to_string(), theme.dim))
                }
                UpdateStatus::Available { version: ver, .. } => Some((
                    t_fmt(locale, "about.available", &[("version", ver)]),
                    theme.accent,
                )),
                UpdateStatus::Error(err) => Some((err.clone(), theme.red)),
                _ => None,
            };

            div()
                .flex()
                .flex_col()
                .gap(px(14.0))
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(14.0))
                        .child(logo_image(64.0, 16.0))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .child(
                                    div()
                                        .font_family(FONT_DISPLAY)
                                        .font_weight(FontWeight::BOLD)
                                        .text_size(px(20.0))
                                        .text_color(theme.bright)
                                        .child("forgetag"),
                                )
                                .child(
                                    div()
                                        .font_family(FONT_MONO)
                                        .text_size(px(11.0))
                                        .text_color(theme.dim)
                                        .child(format!("{} {version}", t(locale, "about.version"))),
                                )
                                .child(
                                    div()
                                        .mt(px(6.0))
                                        .text_size(px(13.0))
                                        .line_height(px(19.0))
                                        .text_color(theme.fg)
                                        .child(t(locale, "about.description")),
                                ),
                        ),
                )
                .child(actions)
                .when_some(status_note, |d, (msg, color)| {
                    d.child(div().text_size(px(13.0)).text_color(color).child(msg))
                })
                .into_any_element()
        }
    };

    let body = div()
        .flex()
        .flex_col()
        .min_h(px(330.0))
        .child(tab_bar)
        .child(tab_content)
        .into_any_element();

    Some(modal_shell(
        "settings",
        t(locale, "settings.title").to_string(),
        None,
        560.0,
        theme,
        cx.listener(|this, _, _, cx| {
            this.settings_open = false;
            cx.notify();
        }),
        body,
        None,
    ))
}

fn segmented_theme(
    current: ThemePreference,
    theme: Theme,
    locale: crate::core::i18n::Locale,
    cx: &mut Context<ForgetagApp>,
) -> AnyElement {
    let options = [
        (ThemePreference::System, t(locale, "common.system")),
        (ThemePreference::Dark, t(locale, "settings.dark")),
        (ThemePreference::Light, t(locale, "settings.light")),
    ];
    let mut row = div()
        .flex()
        .items_center()
        .gap(px(2.0))
        .p(px(3.0))
        .rounded(px(9.0))
        .bg(theme.sunk)
        .border_1()
        .border_color(theme.line);

    for (val, label) in options {
        let active = current == val;
        row = row.child(
            div()
                .id(SharedString::from(format!("seg-theme-{val:?}")))
                .px(px(10.0))
                .py(px(4.0))
                .rounded(px(6.0))
                .bg(if active {
                    theme.raised
                } else {
                    gpui::transparent_black()
                })
                .text_size(px(12.0))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if active { theme.bright } else { theme.dim })
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.store.update(cx, |s, cx| s.set_theme_pref(val, cx));
                    this.sync_input_colors(cx);
                }))
                .child(label),
        );
    }
    row.into_any_element()
}

fn segmented_locale(
    current: LocalePreference,
    theme: Theme,
    locale: crate::core::i18n::Locale,
    cx: &mut Context<ForgetagApp>,
) -> AnyElement {
    let options = [
        (LocalePreference::System, t(locale, "common.system")),
        (LocalePreference::Tr, "Türkçe"),
        (LocalePreference::En, "English"),
    ];
    let mut row = div()
        .flex()
        .items_center()
        .gap(px(2.0))
        .p(px(3.0))
        .rounded(px(9.0))
        .bg(theme.sunk)
        .border_1()
        .border_color(theme.line);

    for (val, label) in options {
        let active = current == val;
        row = row.child(
            div()
                .id(SharedString::from(format!("seg-locale-{val:?}")))
                .px(px(10.0))
                .py(px(4.0))
                .rounded(px(6.0))
                .bg(if active {
                    theme.raised
                } else {
                    gpui::transparent_black()
                })
                .text_size(px(12.0))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if active { theme.bright } else { theme.dim })
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.store.update(cx, |s, cx| s.set_locale_pref(val, cx));
                    this.sync_input_placeholders(cx);
                }))
                .child(label),
        );
    }
    row.into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn settings_action_card(
    id: &'static str,
    title: &'static str,
    subtitle: String,
    icon_name: &'static str,
    button_label: &'static str,
    primary: bool,
    disabled: bool,
    theme: Theme,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> AnyElement {
    let (btn_bg, btn_fg) = if primary {
        (theme.accent, theme.on_accent)
    } else {
        (theme.raised, theme.bright)
    };

    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(14.0))
        .px(px(14.0))
        .py(px(11.0))
        .rounded(px(16.0))
        .border_1()
        .border_color(theme.line)
        .bg(theme.surface)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .flex_1()
                .min_w(px(0.0))
                .child(
                    div()
                        .text_size(px(14.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.bright)
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(theme.dim)
                        .child(subtitle),
                ),
        )
        .child(
            div()
                .id(id)
                .flex()
                .items_center()
                .gap(px(6.0))
                .flex_shrink_0()
                .h(px(36.0))
                .px(px(14.0))
                .rounded(px(10.0))
                .bg(btn_bg)
                .when(!primary, |d| d.border_1().border_color(theme.line))
                .text_size(px(13.0))
                .font_weight(if primary {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(btn_fg)
                .when(disabled, |d| d.opacity(0.5))
                .when(!disabled, |d| d.cursor_pointer().on_click(on_click))
                .child(icon(icon_name, 15.0, btn_fg))
                .child(button_label),
        )
        .into_any_element()
}

pub fn render_command_palette(
    app: &ForgetagApp,
    cx: &mut Context<ForgetagApp>,
) -> Option<AnyElement> {
    if !app.palette_open {
        return None;
    }
    let store = app.store.read(cx);
    let theme = store.theme;
    let locale = store.locale;
    let entries = app.filtered_palette_entries(cx);
    let selected_idx = app.palette_selected.min(entries.len().saturating_sub(1));

    let mut list = div()
        .id("palette-list")
        .flex()
        .flex_col()
        .gap(px(2.0))
        .max_h(px(340.0))
        .overflow_y_scroll()
        .p(px(8.0));

    if entries.is_empty() {
        list = list.child(
            div()
                .py(px(28.0))
                .text_center()
                .text_size(px(13.0))
                .text_color(theme.dim)
                .child(t(locale, "palette.empty")),
        );
    } else {
        let mut last_group: Option<&'static str> = None;
        for (idx, entry) in entries.iter().enumerate() {
            if last_group != Some(entry.group) {
                last_group = Some(entry.group);
                list = list.child(
                    div()
                        .px(px(10.0))
                        .pt(px(if idx == 0 { 2.0 } else { 8.0 }))
                        .pb(px(4.0))
                        .text_size(px(11.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.dim)
                        .child(entry.group),
                );
            }
            let active = idx == selected_idx;
            let action = entry.action.clone();
            list = list.child(
                div()
                    .id(SharedString::from(format!("pal-entry-{idx}")))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
                    .h(px(36.0))
                    .px(px(10.0))
                    .rounded(px(9.0))
                    .bg(if active {
                        theme.selected
                    } else {
                        gpui::transparent_black()
                    })
                    .cursor_pointer()
                    .hover(move |s| s.bg(theme.hover))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.execute_palette_action(action.clone(), cx);
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(9.0))
                            .flex_1()
                            .min_w(px(0.0))
                            .when_some(entry.icon, |d, ic| d.child(icon(ic, 15.0, theme.fg)))
                            .child(
                                div()
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .text_size(px(13.0))
                                    .text_color(theme.bright)
                                    .child(entry.label.clone()),
                            ),
                    )
                    .when_some(entry.hint.clone(), |d, hint| {
                        d.child(
                            div()
                                .font_family(FONT_MONO)
                                .text_size(px(11.0))
                                .text_color(theme.dim)
                                .child(hint),
                        )
                    }),
            );
        }
    }

    Some(
        div()
            .id("palette-scrim")
            .absolute()
            .inset_0()
            .bg(theme.scrim)
            .flex()
            .items_start()
            .justify_center()
            .pt(px(96.0))
            .px(px(20.0))
            .on_click(cx.listener(|this, _, _, cx| {
                this.palette_open = false;
                cx.notify();
            }))
            .child(
                div()
                    .id("palette-modal")
                    .w(px(520.0))
                    .max_w_full()
                    .rounded(px(18.0))
                    .bg(theme.glass_strong_bg)
                    .border_1()
                    .border_color(theme.glass_border)
                    .shadow_lg()
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.0))
                            .h(px(46.0))
                            .px(px(14.0))
                            .border_b_1()
                            .border_color(theme.line)
                            .child(icon("search", 16.0, theme.accent))
                            .child(div().flex_1().h_full().child(app.palette_input.clone())),
                    )
                    .child(list),
            )
            .into_any_element(),
    )
}

pub fn render_right_sheet(
    id: &'static str,
    title: &'static str,
    theme: Theme,
    content: AnyElement,
    on_close: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> AnyElement {
    let close_rc = std::rc::Rc::new(on_close);
    let close_btn = close_rc.clone();

    div()
        .id(SharedString::from(format!("sheet-scrim-{id}")))
        .absolute()
        .inset_0()
        .bg(theme.scrim)
        .flex()
        .justify_end()
        .on_click(move |ev, w, cx| (close_rc)(ev, w, cx))
        .child(
            div()
                .id(SharedString::from(format!("sheet-panel-{id}")))
                .w(px(340.0))
                .max_w(px(380.0))
                .h_full()
                .bg(theme.glass_strong_bg)
                .border_l_1()
                .border_color(theme.glass_border)
                .shadow_lg()
                .flex()
                .flex_col()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .px(px(16.0))
                        .py(px(14.0))
                        .border_b_1()
                        .border_color(theme.line)
                        .child(
                            div()
                                .font_family(FONT_DISPLAY)
                                .font_weight(FontWeight::BOLD)
                                .text_size(px(15.0))
                                .text_color(theme.bright)
                                .child(title),
                        )
                        .child(
                            div()
                                .id(SharedString::from(format!("sheet-close-{id}")))
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(px(28.0))
                                .rounded(px(8.0))
                                .cursor_pointer()
                                .hover(move |s| s.bg(theme.raised))
                                .on_click(move |ev, w, cx| (close_btn)(ev, w, cx))
                                .child(icon("x", 15.0, theme.dim)),
                        ),
                )
                .child(div().flex_1().min_h(px(0.0)).px(px(14.0)).child(content)),
        )
        .into_any_element()
}

pub fn render_transfer_dock(
    app: &ForgetagApp,
    cx: &mut Context<ForgetagApp>,
) -> Option<AnyElement> {
    let store = app.store.read(cx);
    let transfer = store.transfer.as_ref()?;
    let theme = store.theme;
    let locale = store.locale;

    let label = match transfer.label.as_str() {
        "Library backup" => t(locale, "progress.backup").to_string(),
        "Library restore" => t(locale, "progress.restore").to_string(),
        other => other.to_string(),
    };
    let ratio = if transfer.total > 0 {
        Some(transfer.done as f32 / transfer.total as f32)
    } else {
        None
    };

    Some(
        div()
            .absolute()
            .bottom(px(14.0))
            .left_0()
            .right_0()
            .flex()
            .justify_center()
            .child(
                div()
                    .w(px(420.0))
                    .max_w_full()
                    .px(px(14.0))
                    .py(px(12.0))
                    .rounded(px(16.0))
                    .bg(theme.glass_strong_bg)
                    .border_1()
                    .border_color(theme.glass_border)
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .text_size(px(12.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.bright)
                                    .child(label),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .font_family(FONT_MONO)
                                    .text_size(px(11.0))
                                    .text_color(theme.dim)
                                    .child(format!(
                                        "{} / {}",
                                        format_size(transfer.done, locale),
                                        format_size(transfer.total, locale)
                                    )),
                            ),
                    )
                    .child(progress_bar(ratio, theme)),
            )
            .into_any_element(),
    )
}

pub fn render_drop_veil(theme: Theme, locale: crate::core::i18n::Locale) -> AnyElement {
    div()
        .absolute()
        .inset_0()
        .bg(theme.scrim)
        .flex()
        .items_center()
        .justify_center()
        .p(px(20.0))
        .child(
            div()
                .w(px(420.0))
                .px(px(24.0))
                .py(px(34.0))
                .rounded(px(28.0))
                .bg(theme.glass_strong_bg)
                .border_1()
                .border_color(theme.glass_border)
                .shadow_lg()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(6.0))
                .child(icon("upload", 26.0, theme.accent))
                .child(
                    div()
                        .mt(px(4.0))
                        .font_family(FONT_DISPLAY)
                        .font_weight(FontWeight::BOLD)
                        .text_size(px(19.0))
                        .text_color(theme.bright)
                        .child(t(locale, "add.drop")),
                )
                .child(
                    div()
                        .text_size(px(13.0))
                        .text_color(theme.fg)
                        .child(t(locale, "add.dropHint")),
                ),
        )
        .into_any_element()
}

pub fn render_toasts(app: &ForgetagApp, cx: &mut Context<ForgetagApp>) -> Option<AnyElement> {
    let store = app.store.read(cx);
    if store.toasts.is_empty() {
        return None;
    }
    let theme = store.theme;
    let toasts = store.toasts.clone();

    let mut stack = div()
        .absolute()
        .bottom(px(16.0))
        .right(px(16.0))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .w(px(320.0));

    for toast in toasts {
        let id = toast.id;
        let accent = match toast.tone {
            ToastTone::Success => theme.accent,
            ToastTone::Info => theme.focus,
            ToastTone::Error => theme.red,
        };
        stack = stack.child(
            div()
                .id(SharedString::from(format!("toast-{id}")))
                .flex()
                .items_start()
                .justify_between()
                .gap(px(10.0))
                .px(px(14.0))
                .py(px(11.0))
                .rounded(px(14.0))
                .bg(theme.glass_strong_bg)
                .border_1()
                .border_color(accent)
                .shadow_lg()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.store.update(cx, |s, cx| s.dismiss_toast(id, cx));
                }))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .flex_1()
                        .child(
                            div()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme.bright)
                                .child(toast.title),
                        )
                        .when_some(toast.body, |d, body| {
                            d.child(div().text_size(px(12.0)).text_color(theme.dim).child(body))
                        }),
                )
                .child(icon("x", 14.0, theme.dim)),
        );
    }

    Some(stack.into_any_element())
}
