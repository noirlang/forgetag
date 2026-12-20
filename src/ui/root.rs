//! Root GPUI shell for forgetag: three-column desk, floating glass toolbar,
//! responsive sheets, drag-and-drop, keyboard navigation, and dialogs.

use crate::core::{
    i18n::{format_size, t, t_fmt, today_iso},
    library::ItemUpdate,
    prefs::ThemePreference,
    service::LibraryItem,
};
use crate::state::app_store::{AddMode, AppStore};
use crate::ui::{
    assets::FONT_SANS,
    components::text_input::{TextInput, TextInputEvent},
    views::{
        dialogs::{
            render_add_dialog, render_command_palette, render_drop_veil, render_edit_dialog,
            render_right_sheet, render_settings_dialog, render_toasts, render_transfer_dock,
            render_trash_dialog,
        },
        inspector::render_inspector,
        item_list::render_item_list,
        sidebar::render_sidebar,
        toolbar::render_toolbar,
    },
};
use gpui::{
    div, prelude::*, px, Context, Entity, ExternalPaths, FocusHandle, Focusable, IntoElement,
    KeyDownEvent, PathPromptOptions, Render, Subscription, Window,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsTab {
    General,
    Ocr,
    Backup,
    About,
}

#[derive(Clone, Debug)]
pub enum PaletteAction {
    AddFiles,
    AddFolder,
    AddArchive,
    OpenSettings,
    CycleTheme,
    ExportLibrary,
    ImportLibrary,
    Reindex,
    SelectItem(String),
}

#[derive(Clone, Debug)]
pub struct PaletteEntry {
    pub group: &'static str,
    pub label: String,
    pub hint: Option<String>,
    pub icon: Option<&'static str>,
    pub keywords: String,
    pub action: PaletteAction,
}

pub struct ForgetagApp {
    pub store: Entity<AppStore>,
    pub root_focus: FocusHandle,

    pub search_input: Entity<TextInput>,
    pub palette_input: Entity<TextInput>,
    pub form_title: Entity<TextInput>,
    pub form_date: Entity<TextInput>,
    pub form_tags: Entity<TextInput>,
    pub form_notes: Entity<TextInput>,

    pub add_menu_open: bool,
    pub palette_open: bool,
    pub palette_selected: usize,
    pub settings_open: bool,
    pub settings_tab: SettingsTab,
    pub filters_sheet_open: bool,
    pub inspector_sheet_open: bool,
    pub doc_text_expanded: bool,
    pub is_dragging: bool,

    pub editing_item: Option<LibraryItem>,
    pub edit_title_error: Option<String>,
    pub edit_saving: bool,
    pub trashing_item: Option<LibraryItem>,
    pub trash_busy: bool,

    last_draft_initialized: bool,
    _subscriptions: Vec<Subscription>,
}

impl Focusable for ForgetagApp {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.root_focus.clone()
    }
}

impl ForgetagApp {
    pub fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        let store = cx.new(AppStore::new);
        let (theme, locale) = {
            let s = store.read(cx);
            (s.theme, s.locale)
        };

        let search_input = cx.new(|cx| {
            let mut input = TextInput::new(t(locale, "search.placeholder"), false, cx);
            input.set_colors(theme.bright, theme.dim, theme.accent);
            input
        });
        let palette_input = cx.new(|cx| {
            let mut input = TextInput::new(t(locale, "palette.placeholder"), false, cx);
            input.set_colors(theme.bright, theme.dim, theme.accent);
            input
        });
        let form_title = cx.new(|cx| {
            let mut input = TextInput::new("", false, cx);
            input.set_colors(theme.bright, theme.dim, theme.accent);
            input
        });
        let form_date = cx.new(|cx| {
            let mut input = TextInput::new("2026-05-24", false, cx);
            input.set_colors(theme.bright, theme.dim, theme.accent);
            input
        });
        let form_tags = cx.new(|cx| {
            let mut input = TextInput::new(t(locale, "field.tagsPlaceholder"), false, cx);
            input.set_colors(theme.bright, theme.dim, theme.accent);
            input
        });
        let form_notes = cx.new(|cx| {
            let mut input = TextInput::new(t(locale, "field.notesPlaceholder"), true, cx);
            input.set_colors(theme.bright, theme.dim, theme.accent);
            input
        });

        let sub_store = cx.observe(&store, |this, store, cx| {
            let draft_opt = store.read(cx).import_draft.clone();
            match draft_opt {
                Some(draft) if !this.last_draft_initialized => {
                    this.last_draft_initialized = true;
                    let first_title = draft
                        .sources
                        .first()
                        .map(|s| s.title.clone())
                        .unwrap_or_default();
                    this.form_title
                        .update(cx, |i, cx| i.set_value(first_title, cx));
                    this.form_date
                        .update(cx, |i, cx| i.set_value(draft.date, cx));
                    this.form_tags
                        .update(cx, |i, cx| i.set_value(draft.tags, cx));
                    this.form_notes
                        .update(cx, |i, cx| i.set_value(draft.description, cx));
                }
                None => {
                    this.last_draft_initialized = false;
                }
                _ => {}
            }
            cx.notify();
        });

        let sub_search = cx.subscribe(&search_input, |this, _, ev: &TextInputEvent, cx| match ev {
            TextInputEvent::Changed(val) => {
                let q = val.clone();
                this.store.update(cx, |s, cx| s.set_query(q, cx));
            }
            TextInputEvent::Escape => {
                this.clear_search(cx);
            }
            TextInputEvent::ArrowDown => {
                this.store.update(cx, |s, cx| s.select_step(1, cx));
            }
            _ => {}
        });

        let sub_palette = cx.subscribe(
            &palette_input,
            |this, _, ev: &TextInputEvent, cx| match ev {
                TextInputEvent::Changed(_) => {
                    this.palette_selected = 0;
                    cx.notify();
                }
                TextInputEvent::ArrowDown => {
                    let count = this.filtered_palette_entries(cx).len();
                    if count > 0 {
                        this.palette_selected = (this.palette_selected + 1).min(count - 1);
                        cx.notify();
                    }
                }
                TextInputEvent::ArrowUp => {
                    this.palette_selected = this.palette_selected.saturating_sub(1);
                    cx.notify();
                }
                TextInputEvent::Submitted(_) => {
                    let entries = this.filtered_palette_entries(cx);
                    if let Some(entry) = entries.get(this.palette_selected) {
                        let action = entry.action.clone();
                        this.execute_palette_action(action, cx);
                    }
                }
                TextInputEvent::Escape => {
                    this.palette_open = false;
                    cx.notify();
                }
            },
        );

        let sub_title = cx.subscribe(&form_title, |this, _, ev: &TextInputEvent, cx| {
            if matches!(ev, TextInputEvent::Changed(_)) && this.edit_title_error.is_some() {
                this.edit_title_error = None;
                cx.notify();
            }
        });

        Self {
            store,
            root_focus: cx.focus_handle(),
            search_input,
            palette_input,
            form_title,
            form_date,
            form_tags,
            form_notes,
            add_menu_open: false,
            palette_open: false,
            palette_selected: 0,
            settings_open: false,
            settings_tab: SettingsTab::General,
            filters_sheet_open: false,
            inspector_sheet_open: false,
            doc_text_expanded: false,
            is_dragging: false,
            editing_item: None,
            edit_title_error: None,
            edit_saving: false,
            trashing_item: None,
            trash_busy: false,
            last_draft_initialized: false,
            _subscriptions: vec![sub_store, sub_search, sub_palette, sub_title],
        }
    }

    pub fn sync_input_colors(&mut self, cx: &mut Context<Self>) {
        let theme = self.store.read(cx).theme;
        for input in [
            &self.search_input,
            &self.palette_input,
            &self.form_title,
            &self.form_date,
            &self.form_tags,
            &self.form_notes,
        ] {
            input.update(cx, |i, cx| {
                i.set_colors(theme.bright, theme.dim, theme.accent);
                cx.notify();
            });
        }
    }

    pub fn sync_input_placeholders(&mut self, cx: &mut Context<Self>) {
        let locale = self.store.read(cx).locale;
        self.search_input.update(cx, |i, cx| {
            i.set_placeholder(t(locale, "search.placeholder"));
            cx.notify();
        });
        self.palette_input.update(cx, |i, cx| {
            i.set_placeholder(t(locale, "palette.placeholder"));
            cx.notify();
        });
        self.form_tags.update(cx, |i, cx| {
            i.set_placeholder(t(locale, "field.tagsPlaceholder"));
            cx.notify();
        });
        self.form_notes.update(cx, |i, cx| {
            i.set_placeholder(t(locale, "field.notesPlaceholder"));
            cx.notify();
        });
    }

    pub fn clear_search(&mut self, cx: &mut Context<Self>) {
        self.search_input.update(cx, |i, cx| i.set_value("", cx));
        self.store
            .update(cx, |s, cx| s.set_query(String::new(), cx));
    }

    pub fn clear_all_filters(&mut self, cx: &mut Context<Self>) {
        self.search_input.update(cx, |i, cx| i.set_value("", cx));
        self.store.update(cx, |s, cx| s.clear_filters(cx));
    }

    pub fn open_settings(&mut self, cx: &mut Context<Self>) {
        self.settings_open = true;
        self.settings_tab = SettingsTab::General;
        cx.notify();
    }

    pub fn open_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.palette_open = !self.palette_open;
        self.palette_selected = 0;
        if self.palette_open {
            self.palette_input.update(cx, |i, cx| i.set_value("", cx));
            let fh = self.palette_input.read(cx).focus_handle.clone();
            window.focus(&fh, cx);
        }
        cx.notify();
    }

    pub fn open_edit_dialog(
        &mut self,
        item: LibraryItem,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.form_title
            .update(cx, |i, cx| i.set_value(item.title.clone(), cx));
        self.form_date
            .update(cx, |i, cx| i.set_value(item.date.clone(), cx));
        self.form_tags
            .update(cx, |i, cx| i.set_value(item.tags.clone(), cx));
        self.form_notes
            .update(cx, |i, cx| i.set_value(item.description.clone(), cx));
        self.editing_item = Some(item);
        self.edit_title_error = None;
        self.edit_saving = false;
        let fh = self.form_title.read(cx).focus_handle.clone();
        window.focus(&fh, cx);
        cx.notify();
    }

    pub fn submit_edit(&mut self, cx: &mut Context<Self>) {
        let Some(item) = self.editing_item.clone() else {
            return;
        };
        let title = self.form_title.read(cx).text().to_string();
        if title.trim().is_empty() {
            let locale = self.store.read(cx).locale;
            self.edit_title_error = Some(t(locale, "field.titleRequired").to_string());
            cx.notify();
            return;
        }
        let update = ItemUpdate {
            title,
            date: self.form_date.read(cx).text().to_string(),
            tags: self.form_tags.read(cx).text().to_string(),
            description: self.form_notes.read(cx).text().to_string(),
        };
        self.edit_saving = true;
        cx.notify();

        let weak_app = cx.weak_entity();
        self.store.update(cx, |s, cx| {
            s.update_item(
                item.id,
                update,
                move |ok, _, cx| {
                    let _ = weak_app.update(cx, |app, cx| {
                        app.edit_saving = false;
                        if ok {
                            app.editing_item = None;
                            app.edit_title_error = None;
                        }
                        cx.notify();
                    });
                },
                cx,
            );
        });
    }

    pub fn confirm_trash(&mut self, cx: &mut Context<Self>) {
        let Some(item) = self.trashing_item.clone() else {
            return;
        };
        self.trash_busy = true;
        cx.notify();

        let weak_app = cx.weak_entity();
        self.store.update(cx, |s, cx| {
            s.trash_item(
                item.id,
                move |ok, _, cx| {
                    let _ = weak_app.update(cx, |app, cx| {
                        app.trash_busy = false;
                        if ok {
                            app.trashing_item = None;
                            app.inspector_sheet_open = false;
                        }
                        cx.notify();
                    });
                },
                cx,
            );
        });
    }

    pub fn submit_import(&mut self, mode: AddMode, cx: &mut Context<Self>) {
        let single = self
            .store
            .read(cx)
            .import_draft
            .as_ref()
            .is_some_and(|d| d.sources.len() == 1);
        let title_override = if single {
            Some(self.form_title.read(cx).text().to_string())
        } else {
            None
        };
        let date = self.form_date.read(cx).text().to_string();
        let tags = self.form_tags.read(cx).text().to_string();
        let description = self.form_notes.read(cx).text().to_string();

        self.store.update(cx, |s, cx| {
            s.commit_import(mode, title_override, date, tags, description, cx);
        });
    }

    pub fn prompt_add_files(&mut self, archive_only: bool, cx: &mut Context<Self>) {
        let locale = self.store.read(cx).locale;
        let prompt = t(
            locale,
            if archive_only {
                "add.archive"
            } else {
                "add.file"
            },
        );
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some(prompt.into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await {
                if !paths.is_empty() {
                    let _ = this.update(cx, |app, cx| {
                        app.store.update(cx, |s, cx| s.add_paths(paths, cx));
                    });
                }
            }
        })
        .detach();
    }

    pub fn prompt_add_folder(&mut self, cx: &mut Context<Self>) {
        let locale = self.store.read(cx).locale;
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: true,
            prompt: Some(t(locale, "add.folder").into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await {
                if !paths.is_empty() {
                    let _ = this.update(cx, |app, cx| {
                        app.store.update(cx, |s, cx| s.add_paths(paths, cx));
                    });
                }
            }
        })
        .detach();
    }

    pub fn prompt_export_library(&mut self, cx: &mut Context<Self>) {
        let default_dir = dirs::home_dir().unwrap_or_else(|| std::path::PathBuf::from("."));
        let suggested = format!("forgetag-library-{}.zip", today_iso());
        let rx = cx.prompt_for_new_path(&default_dir, Some(&suggested));
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(mut path))) = rx.await {
                if path.extension().is_none() {
                    path.set_extension("zip");
                }
                let _ = this.update(cx, |app, cx| {
                    app.store.update(cx, |s, cx| s.export_library(path, cx));
                });
            }
        })
        .detach();
    }

    pub fn prompt_import_library(&mut self, cx: &mut Context<Self>) {
        let locale = self.store.read(cx).locale;
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(t(locale, "backup.import").into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await {
                if let Some(first) = paths.into_iter().next() {
                    let _ = this.update(cx, |app, cx| {
                        app.store
                            .update(cx, |s, cx| s.import_library_archive(first, cx));
                    });
                }
            }
        })
        .detach();
    }

    pub fn filtered_palette_entries(&self, cx: &gpui::App) -> Vec<PaletteEntry> {
        let store = self.store.read(cx);
        let locale = store.locale;
        let group_actions = t(locale, "palette.actions");
        let group_items = t(locale, "palette.items");
        let next_theme = store.next_theme_pref();
        let next_theme_label = t(
            locale,
            match next_theme {
                ThemePreference::Dark => "settings.dark",
                ThemePreference::Light => "settings.light",
                ThemePreference::System => "common.system",
            },
        );
        let theme_icon = match next_theme {
            ThemePreference::Dark => "moon",
            ThemePreference::Light => "sun",
            ThemePreference::System => "monitor",
        };

        let mut all = vec![
            PaletteEntry {
                group: group_actions,
                label: t(locale, "add.file").to_string(),
                hint: None,
                icon: Some("file-plus-2"),
                keywords: t(locale, "common.add").to_string(),
                action: PaletteAction::AddFiles,
            },
            PaletteEntry {
                group: group_actions,
                label: t(locale, "add.folder").to_string(),
                hint: None,
                icon: Some("folder-plus"),
                keywords: t(locale, "common.add").to_string(),
                action: PaletteAction::AddFolder,
            },
            PaletteEntry {
                group: group_actions,
                label: t(locale, "add.archive").to_string(),
                hint: None,
                icon: Some("archive"),
                keywords: t(locale, "common.add").to_string(),
                action: PaletteAction::AddArchive,
            },
            PaletteEntry {
                group: group_actions,
                label: t(locale, "nav.settings").to_string(),
                hint: None,
                icon: Some("settings"),
                keywords: String::new(),
                action: PaletteAction::OpenSettings,
            },
            PaletteEntry {
                group: group_actions,
                label: t_fmt(locale, "palette.theme", &[("theme", next_theme_label)]),
                hint: None,
                icon: Some(theme_icon),
                keywords: String::new(),
                action: PaletteAction::CycleTheme,
            },
            PaletteEntry {
                group: group_actions,
                label: t(locale, "backup.export").to_string(),
                hint: None,
                icon: Some("download"),
                keywords: String::new(),
                action: PaletteAction::ExportLibrary,
            },
            PaletteEntry {
                group: group_actions,
                label: t(locale, "backup.import").to_string(),
                hint: None,
                icon: Some("upload"),
                keywords: String::new(),
                action: PaletteAction::ImportLibrary,
            },
            PaletteEntry {
                group: group_actions,
                label: t(locale, "ocr.reindex").to_string(),
                hint: None,
                icon: Some("refresh-cw"),
                keywords: String::new(),
                action: PaletteAction::Reindex,
            },
        ];

        for item in store.snapshot.items.iter().take(300) {
            all.push(PaletteEntry {
                group: group_items,
                label: item.title.clone(),
                hint: item.size.map(|sz| format_size(sz, locale)),
                icon: None,
                keywords: format!("{} {}", item.tags, item.description),
                action: PaletteAction::SelectItem(item.id.clone()),
            });
        }

        let needle = forgetag_search::fold(self.palette_input.read(cx).text().trim());
        if needle.is_empty() {
            return all;
        }
        all.into_iter()
            .filter(|e| {
                let hay = forgetag_search::fold(&format!("{} {}", e.label, e.keywords));
                hay.contains(&needle)
            })
            .collect()
    }

    pub fn execute_palette_action(&mut self, action: PaletteAction, cx: &mut Context<Self>) {
        self.palette_open = false;
        match action {
            PaletteAction::AddFiles => self.prompt_add_files(false, cx),
            PaletteAction::AddFolder => self.prompt_add_folder(cx),
            PaletteAction::AddArchive => self.prompt_add_files(true, cx),
            PaletteAction::OpenSettings => self.open_settings(cx),
            PaletteAction::CycleTheme => {
                self.store.update(cx, |s, cx| s.cycle_theme(cx));
                self.sync_input_colors(cx);
            }
            PaletteAction::ExportLibrary => self.prompt_export_library(cx),
            PaletteAction::ImportLibrary => self.prompt_import_library(cx),
            PaletteAction::Reindex => self.store.update(cx, |s, cx| s.reindex_library(cx)),
            PaletteAction::SelectItem(id) => {
                self.search_input.update(cx, |i, cx| i.set_value("", cx));
                self.store.update(cx, |s, cx| {
                    s.clear_filters(cx);
                    s.select_item(id, cx);
                });
            }
        }
        cx.notify();
    }

    fn on_global_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = event.keystroke.key.as_str();
        let mod_key = event.keystroke.modifiers.control || event.keystroke.modifiers.platform;

        if mod_key {
            match key {
                "k" | "K" => {
                    self.open_palette(window, cx);
                    cx.stop_propagation();
                    return;
                }
                "f" | "F" => {
                    let fh = self.search_input.read(cx).focus_handle.clone();
                    window.focus(&fh, cx);
                    cx.stop_propagation();
                    return;
                }
                _ => {}
            }
        }

        if key == "escape" {
            if self.palette_open {
                self.palette_open = false;
                cx.notify();
                return;
            }
            if self.settings_open {
                self.settings_open = false;
                cx.notify();
                return;
            }
            if self.editing_item.is_some() {
                self.editing_item = None;
                self.edit_title_error = None;
                cx.notify();
                return;
            }
            if self.trashing_item.is_some() && !self.trash_busy {
                self.trashing_item = None;
                cx.notify();
                return;
            }
            if self.store.read(cx).import_draft.is_some() {
                self.store.update(cx, |s, cx| s.cancel_import(cx));
                return;
            }
            if self.add_menu_open || self.filters_sheet_open || self.inspector_sheet_open {
                self.add_menu_open = false;
                self.filters_sheet_open = false;
                self.inspector_sheet_open = false;
                cx.notify();
                return;
            }
        }

        // List navigation when no modal is open
        let any_modal = self.palette_open
            || self.settings_open
            || self.editing_item.is_some()
            || self.trashing_item.is_some()
            || self.store.read(cx).import_draft.is_some();
        if any_modal {
            return;
        }

        match key {
            "down" => {
                self.store.update(cx, |s, cx| s.select_step(1, cx));
            }
            "up" => {
                self.store.update(cx, |s, cx| s.select_step(-1, cx));
            }
            "home" => {
                self.store.update(cx, |s, cx| s.select_first(cx));
            }
            "end" => {
                self.store.update(cx, |s, cx| s.select_last(cx));
            }
            "enter" => {
                if let Some(id) = self.store.read(cx).selected_item().map(|i| i.id.clone()) {
                    self.store.update(cx, |s, cx| s.reveal_item(id, cx));
                }
            }
            "delete" => {
                if let Some(item) = self.store.read(cx).selected_item().cloned() {
                    self.trashing_item = Some(item);
                    cx.notify();
                }
            }
            _ => {}
        }
    }
}

impl Render for ForgetagApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport_w: f32 = window.viewport_size().width.into();
        let compact_widths = viewport_w <= 1240.0;
        let compact_inspector = viewport_w <= 900.0;
        let compact_rail = viewport_w <= 760.0;

        let rail_w = if compact_widths { 176.0 } else { 224.0 };
        let inspector_w = if compact_widths {
            300.0
        } else {
            (viewport_w * 0.31).clamp(320.0, 420.0)
        };

        let (theme, locale) = {
            let s = self.store.read(cx);
            (s.theme, s.locale)
        };

        let sidebar_el = render_sidebar(self, false, cx);
        let list_el = render_item_list(self, compact_inspector, cx);
        let inspector_el = render_inspector(self, false, compact_widths, cx);
        let toolbar_el = render_toolbar(self, compact_rail, window, cx);

        let add_dialog = render_add_dialog(self, cx);
        let edit_dialog = render_edit_dialog(self, cx);
        let trash_dialog = render_trash_dialog(self, cx);
        let settings_dialog = render_settings_dialog(self, cx);
        let palette_dialog = render_command_palette(self, cx);
        let transfer_dock = render_transfer_dock(self, cx);
        let toasts = render_toasts(self, cx);

        div()
            .id("forgetag-shell")
            .track_focus(&self.root_focus)
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(theme.bg)
            .text_color(theme.fg)
            .font_family(FONT_SANS)
            .on_key_down(cx.listener(Self::on_global_key_down))
            .on_drag_move::<ExternalPaths>(cx.listener(|this, _, _, cx| {
                if !this.is_dragging {
                    this.is_dragging = true;
                    cx.notify();
                }
            }))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                this.is_dragging = false;
                let list = paths.paths().to_vec();
                if !list.is_empty() {
                    this.store.update(cx, |s, cx| s.add_paths(list, cx));
                }
                cx.notify();
            }))
            // Three-column opaque desk
            .child(
                div()
                    .flex()
                    .size_full()
                    .when(!compact_rail, |d| {
                        d.child(
                            div()
                                .w(px(rail_w))
                                .flex_shrink_0()
                                .h_full()
                                .bg(theme.sunk)
                                .border_r_1()
                                .border_color(theme.pane_line)
                                .child(sidebar_el),
                        )
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .h_full()
                            .bg(theme.bg)
                            .child(list_el),
                    )
                    .when(!compact_inspector, |d| {
                        d.child(
                            div()
                                .w(px(inspector_w))
                                .flex_shrink_0()
                                .h_full()
                                .bg(theme.surface)
                                .border_l_1()
                                .border_color(theme.pane_line)
                                .child(inspector_el),
                        )
                    }),
            )
            // Single persistent glass toolbar
            .child(toolbar_el)
            // Responsive right-side sheets
            .when(compact_inspector && self.inspector_sheet_open, |d| {
                let sheet_inspector = render_inspector(self, true, compact_widths, cx);
                d.child(render_right_sheet(
                    "inspector",
                    t(locale, "inspector.label"),
                    theme,
                    sheet_inspector,
                    cx.listener(|this, _, _, cx| {
                        this.inspector_sheet_open = false;
                        cx.notify();
                    }),
                ))
            })
            .when(compact_rail && self.filters_sheet_open, |d| {
                let sheet_sidebar = render_sidebar(self, true, cx);
                d.child(render_right_sheet(
                    "filters",
                    t(locale, "nav.filters"),
                    theme,
                    sheet_sidebar,
                    cx.listener(|this, _, _, cx| {
                        this.filters_sheet_open = false;
                        cx.notify();
                    }),
                ))
            })
            // Floating status & drop veil
            .when_some(transfer_dock, |d, el| d.child(el))
            .when(self.is_dragging, |d| {
                d.child(render_drop_veil(theme, locale))
            })
            // Modal dialogs
            .when_some(add_dialog, |d, el| d.child(el))
            .when_some(edit_dialog, |d, el| d.child(el))
            .when_some(trash_dialog, |d, el| d.child(el))
            .when_some(settings_dialog, |d, el| d.child(el))
            .when_some(palette_dialog, |d, el| d.child(el))
            // Toasts on top
            .when_some(toasts, |d, el| d.child(el))
    }
}
