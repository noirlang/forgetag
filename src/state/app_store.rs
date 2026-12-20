//! Central GPUI state store for forgetag: library snapshot, search, previews, import flow,
//! OCR/backup/update operations, toasts, and reactive background tasks.

use crate::core::{
    i18n::{error_message, file_name_from_path, parse_tags, plural, t, t_fmt, today_iso, Locale},
    library::{ImportRequest, ItemUpdate},
    prefs::{detect_system_dark, LocalePreference, ThemePreference, UiPreferences},
    service::{
        DuplicateMatch, ForgetagService, ItemPreview, LibraryItem, LibrarySnapshot, OcrSettings,
        SearchHit, TagCount, TransferProgress,
    },
    update::{check_for_update, UpdateStatus},
    worker::{IndexProgress, WorkerEvent},
};
use crate::ui::theme::{Theme, ThemeMode};
use gpui::{Context, Image, ImageFormat, RenderImage, Task};
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::{mpsc, Arc},
    time::Duration,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KindFilter {
    All,
    File,
    Folder,
    Archive,
}

impl KindFilter {
    pub fn matches(&self, kind: &str) -> bool {
        match self {
            KindFilter::All => true,
            KindFilter::File => kind == "file",
            KindFilter::Folder => kind == "folder",
            KindFilter::Archive => kind == "archive",
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct KindCounts {
    pub all: usize,
    pub file: usize,
    pub folder: usize,
    pub archive: usize,
}

impl KindCounts {
    pub fn get(&self, kind: KindFilter) -> usize {
        match kind {
            KindFilter::All => self.all,
            KindFilter::File => self.file,
            KindFilter::Folder => self.folder,
            KindFilter::Archive => self.archive,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ImportSource {
    pub kind: String,
    pub source: String,
    pub title: String,
}

#[derive(Clone, Debug)]
pub struct ImportDraft {
    pub sources: Vec<ImportSource>,
    pub date: String,
    pub tags: String,
    pub description: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportBusy {
    Checking,
    Copying { current: usize, total: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddMode {
    Check,
    All,
    Skip,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastTone {
    Success,
    Info,
    Error,
}

#[derive(Clone, Debug)]
pub struct ToastItem {
    pub id: u64,
    pub tone: ToastTone,
    pub title: String,
    pub body: Option<String>,
}

#[derive(Clone)]
pub struct PreviewState {
    pub item_id: String,
    pub loading: bool,
    pub preview: Option<ItemPreview>,
    pub image: Option<Arc<RenderImage>>,
    pub error: Option<String>,
}

pub struct AppStore {
    pub service: Option<Arc<ForgetagService>>,
    pub prefs: UiPreferences,
    pub system_dark: bool,
    pub theme: Theme,
    pub locale: Locale,

    pub snapshot: LibrarySnapshot,
    pub loaded: bool,
    pub query: String,
    pub selected_tags: Vec<String>,
    pub kind: KindFilter,
    pub hits: Option<Vec<SearchHit>>,
    pub selected_id: Option<String>,

    pub transfer: Option<TransferProgress>,
    pub transferring: bool,
    pub indexing: Option<IndexProgress>,

    pub preview: Option<PreviewState>,
    pub ocr_settings: Option<OcrSettings>,
    pub ocr_loading: bool,
    pub update_status: UpdateStatus,

    pub import_draft: Option<ImportDraft>,
    pub import_duplicates: Vec<DuplicateMatch>,
    pub import_busy: Option<ImportBusy>,

    pub toasts: Vec<ToastItem>,
    next_toast_id: u64,

    search_task: Option<Task<()>>,
    preview_task: Option<Task<()>>,
}

impl AppStore {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let prefs = UiPreferences::load();
        let system_dark = detect_system_dark();
        let theme = Self::resolve_theme(prefs.theme, system_dark);
        let locale = Locale::resolve(prefs.locale);

        let (service, worker_rx) = match ForgetagService::open_default() {
            Ok((svc, rx)) => (Some(Arc::new(svc)), Some(rx)),
            Err(err) => {
                eprintln!("[forgetag] failed to initialize service: {err}");
                (None, None)
            }
        };

        let mut store = Self {
            service,
            prefs,
            system_dark,
            theme,
            locale,
            snapshot: LibrarySnapshot::default(),
            loaded: false,
            query: String::new(),
            selected_tags: Vec::new(),
            kind: KindFilter::All,
            hits: None,
            selected_id: None,
            transfer: None,
            transferring: false,
            indexing: None,
            preview: None,
            ocr_settings: None,
            ocr_loading: false,
            update_status: UpdateStatus::Idle,
            import_draft: None,
            import_duplicates: Vec::new(),
            import_busy: None,
            toasts: Vec::new(),
            next_toast_id: 1,
            search_task: None,
            preview_task: None,
        };

        if let Some(rx) = worker_rx {
            store.spawn_worker_listener(rx, cx);
        }
        store.refresh(cx);
        store
    }

    #[cfg(test)]
    pub fn new_for_test(service: Option<Arc<ForgetagService>>) -> Self {
        Self {
            service,
            prefs: UiPreferences::default(),
            system_dark: true,
            theme: Theme::dark(),
            locale: Locale::En,
            snapshot: LibrarySnapshot::default(),
            loaded: true,
            query: String::new(),
            selected_tags: Vec::new(),
            kind: KindFilter::All,
            hits: None,
            selected_id: None,
            transfer: None,
            transferring: false,
            indexing: None,
            preview: None,
            ocr_settings: None,
            ocr_loading: false,
            update_status: UpdateStatus::Idle,
            import_draft: None,
            import_duplicates: Vec::new(),
            import_busy: None,
            toasts: Vec::new(),
            next_toast_id: 1,
            search_task: None,
            preview_task: None,
        }
    }

    fn resolve_theme(pref: ThemePreference, system_dark: bool) -> Theme {
        let mode = match pref {
            ThemePreference::Dark => ThemeMode::Dark,
            ThemePreference::Light => ThemeMode::Light,
            ThemePreference::System => {
                if system_dark {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                }
            }
        };
        Theme::from_mode(mode)
    }

    pub fn set_theme_pref(&mut self, pref: ThemePreference, cx: &mut Context<Self>) {
        self.prefs.theme = pref;
        self.theme = Self::resolve_theme(pref, self.system_dark);
        self.prefs.save();
        cx.notify();
    }

    pub fn next_theme_pref(&self) -> ThemePreference {
        match self.prefs.theme {
            ThemePreference::System => {
                if self.theme.mode == ThemeMode::Dark {
                    ThemePreference::Light
                } else {
                    ThemePreference::Dark
                }
            }
            ThemePreference::Dark => ThemePreference::Light,
            ThemePreference::Light => ThemePreference::System,
        }
    }

    pub fn cycle_theme(&mut self, cx: &mut Context<Self>) {
        let next = self.next_theme_pref();
        self.set_theme_pref(next, cx);
    }

    pub fn set_locale_pref(&mut self, pref: LocalePreference, cx: &mut Context<Self>) {
        self.prefs.locale = pref;
        self.locale = Locale::resolve(pref);
        self.prefs.save();
        cx.notify();
    }

    pub fn push_toast(
        &mut self,
        tone: ToastTone,
        title: impl Into<String>,
        body: Option<String>,
        duration_ms: u64,
        cx: &mut Context<Self>,
    ) {
        let id = self.next_toast_id;
        self.next_toast_id += 1;
        self.toasts.push(ToastItem {
            id,
            tone,
            title: title.into(),
            body,
        });
        if self.toasts.len() > 4 {
            self.toasts.remove(0);
        }
        cx.notify();

        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(duration_ms))
                .await;
            let _ = this.update(cx, |s, cx| {
                s.toasts.retain(|t| t.id != id);
                cx.notify();
            });
        })
        .detach();
    }

    pub fn dismiss_toast(&mut self, id: u64, cx: &mut Context<Self>) {
        self.toasts.retain(|t| t.id != id);
        cx.notify();
    }

    fn spawn_worker_listener(&self, rx: mpsc::Receiver<WorkerEvent>, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            Self::continue_worker_listener(this, rx, cx).await;
        })
        .detach();
    }

    async fn continue_worker_listener(
        this: gpui::WeakEntity<Self>,
        mut rx: mpsc::Receiver<WorkerEvent>,
        cx: &mut gpui::AsyncApp,
    ) {
        loop {
            let batch = cx
                .background_executor()
                .spawn(async move {
                    let first = rx.recv().ok()?;
                    let mut events = vec![first];
                    while let Ok(ev) = rx.try_recv() {
                        events.push(ev);
                    }
                    Some((rx, events))
                })
                .await;

            let Some((next_rx, events)) = batch else {
                break;
            };
            rx = next_rx;

            let mut should_refresh = false;
            let mut last_progress = None;
            for ev in events {
                match ev {
                    WorkerEvent::IndexProgress(p) => {
                        last_progress = Some(if p.pending > 0 { Some(p) } else { None });
                    }
                    WorkerEvent::LibraryChanged => {
                        should_refresh = true;
                    }
                }
            }

            let ok = this
                .update(cx, |s, cx| {
                    if let Some(p) = last_progress {
                        s.indexing = p;
                        cx.notify();
                    }
                    if should_refresh {
                        s.refresh(cx);
                    }
                })
                .is_ok();
            if !ok {
                break;
            }
        }
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        let Some(svc) = self.service.clone() else {
            self.loaded = true;
            cx.notify();
            return;
        };

        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { svc.list_items() })
                .await;

            let _ = this.update(cx, |s, cx| {
                match result {
                    Ok(next) => {
                        let prev_selected = s.selected_id.clone();
                        s.snapshot = next;
                        if let Some(id) = prev_selected {
                            if !s.snapshot.items.iter().any(|item| item.id == id) {
                                s.selected_id = None;
                            }
                        }
                        s.loaded = true;
                        s.schedule_search(0, cx);
                        s.ensure_preview_loaded(cx);
                    }
                    Err(err) => {
                        s.loaded = true;
                        let msg = error_message(s.locale, &err);
                        s.push_toast(ToastTone::Error, msg, None, 4500, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn set_query(&mut self, query: String, cx: &mut Context<Self>) {
        if self.query == query {
            return;
        }
        self.query = query;
        self.schedule_search(120, cx);
        cx.notify();
    }

    pub fn set_kind(&mut self, kind: KindFilter, cx: &mut Context<Self>) {
        self.kind = kind;
        self.ensure_preview_loaded(cx);
        cx.notify();
    }

    pub fn toggle_tag(&mut self, tag: String, cx: &mut Context<Self>) {
        if let Some(pos) = self.selected_tags.iter().position(|t| t == &tag) {
            self.selected_tags.remove(pos);
        } else {
            self.selected_tags.push(tag);
        }
        self.schedule_search(0, cx);
        cx.notify();
    }

    pub fn clear_filters(&mut self, cx: &mut Context<Self>) {
        self.selected_tags.clear();
        self.kind = KindFilter::All;
        self.query.clear();
        self.hits = None;
        self.search_task = None;
        self.ensure_preview_loaded(cx);
        cx.notify();
    }

    pub fn has_filters(&self) -> bool {
        !self.query.trim().is_empty()
            || !self.selected_tags.is_empty()
            || self.kind != KindFilter::All
    }

    fn schedule_search(&mut self, delay_ms: u64, cx: &mut Context<Self>) {
        if self.query.trim().is_empty() && self.selected_tags.is_empty() {
            self.hits = None;
            self.search_task = None;
            self.ensure_preview_loaded(cx);
            return;
        }
        let Some(svc) = self.service.clone() else {
            return;
        };
        let query = self.query.clone();
        let tags = self.selected_tags.clone();

        self.search_task = Some(cx.spawn(async move |this, cx| {
            if delay_ms > 0 {
                cx.background_executor()
                    .timer(Duration::from_millis(delay_ms))
                    .await;
            }
            let result = cx
                .background_executor()
                .spawn(async move { svc.search_items(&query, &tags) })
                .await;

            let _ = this.update(cx, |s, cx| {
                match result {
                    Ok(hits) => {
                        s.hits = Some(hits);
                        s.ensure_preview_loaded(cx);
                    }
                    Err(err) => {
                        let msg = error_message(s.locale, &err);
                        s.push_toast(ToastTone::Error, msg, None, 4500, cx);
                    }
                }
                cx.notify();
            });
        }));
    }

    pub fn scoped_items(&self) -> Vec<&LibraryItem> {
        let Some(hits) = &self.hits else {
            return self.snapshot.items.iter().collect();
        };
        let by_id: HashMap<&str, &LibraryItem> = self
            .snapshot
            .items
            .iter()
            .map(|item| (item.id.as_str(), item))
            .collect();
        hits.iter()
            .filter_map(|hit| by_id.get(hit.id.as_str()).copied())
            .collect()
    }

    pub fn kind_counts(&self) -> KindCounts {
        let scoped = self.scoped_items();
        let mut counts = KindCounts {
            all: scoped.len(),
            ..Default::default()
        };
        for item in scoped {
            match item.kind.as_str() {
                "file" => counts.file += 1,
                "folder" => counts.folder += 1,
                "archive" => counts.archive += 1,
                _ => {}
            }
        }
        counts
    }

    pub fn visible_items(&self) -> Vec<&LibraryItem> {
        self.scoped_items()
            .into_iter()
            .filter(|item| self.kind.matches(&item.kind))
            .collect()
    }

    pub fn tag_counts(&self) -> Vec<TagCount> {
        let visible = self.visible_items();
        let mut counts: HashMap<String, u32> = HashMap::new();
        for item in visible {
            let unique: HashSet<String> = parse_tags(&item.tags)
                .into_iter()
                .map(|tag| forgetag_search::fold(&tag))
                .collect();
            for tag in unique {
                *counts.entry(tag).or_insert(0) += 1;
            }
        }
        self.snapshot
            .tags
            .iter()
            .map(|tag| TagCount {
                name: tag.name.clone(),
                count: counts
                    .get(&forgetag_search::fold(&tag.name))
                    .copied()
                    .unwrap_or(0),
            })
            .collect()
    }

    pub fn snippet_for(&self, id: &str) -> Option<&str> {
        self.hits
            .as_ref()?
            .iter()
            .find(|h| h.id == id)
            .and_then(|h| h.snippet.as_deref())
    }

    pub fn selected_item(&self) -> Option<&LibraryItem> {
        let visible = self.visible_items();
        if let Some(id) = &self.selected_id {
            if let Some(found) = visible.iter().find(|item| &item.id == id) {
                return Some(*found);
            }
        }
        visible.first().copied()
    }

    pub fn select_item(&mut self, id: String, cx: &mut Context<Self>) {
        if self.selected_id.as_deref() == Some(id.as_str()) {
            return;
        }
        self.selected_id = Some(id);
        self.ensure_preview_loaded(cx);
        cx.notify();
    }

    pub fn select_step(&mut self, delta: isize, cx: &mut Context<Self>) {
        let visible = self.visible_items();
        if visible.is_empty() {
            return;
        }
        let current_id = self.selected_item().map(|i| i.id.clone());
        let idx = current_id
            .as_deref()
            .and_then(|id| visible.iter().position(|i| i.id == id))
            .unwrap_or(0) as isize;
        let next = (idx + delta).clamp(0, (visible.len() - 1) as isize) as usize;
        let next_id = visible[next].id.clone();
        self.select_item(next_id, cx);
    }

    pub fn select_first(&mut self, cx: &mut Context<Self>) {
        if let Some(first) = self.visible_items().first() {
            let id = first.id.clone();
            self.select_item(id, cx);
        }
    }

    pub fn select_last(&mut self, cx: &mut Context<Self>) {
        if let Some(last) = self.visible_items().last() {
            let id = last.id.clone();
            self.select_item(id, cx);
        }
    }

    pub fn ensure_preview_loaded(&mut self, cx: &mut Context<Self>) {
        let Some(item) = self.selected_item() else {
            self.preview = None;
            self.preview_task = None;
            return;
        };
        let item_id = item.id.clone();
        let Some(svc) = self.service.clone() else {
            return;
        };

        self.preview = Some(PreviewState {
            item_id: item_id.clone(),
            loading: true,
            preview: None,
            image: None,
            error: None,
        });

        let svg_renderer = cx.svg_renderer();
        self.preview_task = Some(cx.spawn(async move |this, cx| {
            let id_clone = item_id.clone();
            let result = cx
                .background_executor()
                .spawn(async move {
                    let prev = svc.item_preview(&id_clone)?;
                    let wants_image = (prev.preview_type == "image" || prev.preview_type == "pdf")
                        && !prev.needs_pdf_tools;
                    let image = if wants_image {
                        match svc.item_image(&id_clone) {
                            Ok((bytes, mime)) => {
                                let fmt = detect_image_format(&bytes, mime);
                                let decoded = Image::from_bytes(fmt, bytes)
                                    .to_image_data(svg_renderer)
                                    .map_err(|_| {
                                        "This image format cannot be previewed.".to_string()
                                    })?;
                                Some(decoded)
                            }
                            Err(err) => return Err(err),
                        }
                    } else {
                        None
                    };
                    Ok::<(ItemPreview, Option<Arc<RenderImage>>), String>((prev, image))
                })
                .await;

            let _ = this.update(cx, |s, cx| {
                if s.preview.as_ref().is_some_and(|p| p.item_id == item_id) {
                    match result {
                        Ok((prev, image)) => {
                            s.preview = Some(PreviewState {
                                item_id,
                                loading: false,
                                preview: Some(prev),
                                image,
                                error: None,
                            });
                        }
                        Err(err) => {
                            let msg = error_message(s.locale, &err);
                            s.preview = Some(PreviewState {
                                item_id,
                                loading: false,
                                preview: None,
                                image: None,
                                error: Some(msg),
                            });
                        }
                    }
                    cx.notify();
                }
            });
        }));
    }

    pub fn reveal_item(&mut self, id: String, cx: &mut Context<Self>) {
        self.select_item(id.clone(), cx);
        let Some(svc) = self.service.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { svc.reveal_item(&id) })
                .await;
            let _ = this.update(cx, |s, cx| match res {
                Ok(()) => {
                    let msg = t(s.locale, "toast.revealed");
                    s.push_toast(ToastTone::Success, msg, None, 2200, cx);
                }
                Err(err) => {
                    let msg = error_message(s.locale, &err);
                    s.push_toast(ToastTone::Error, msg, None, 4500, cx);
                }
            });
        })
        .detach();
    }

    pub fn update_item(
        &mut self,
        id: String,
        update: ItemUpdate,
        on_done: impl FnOnce(bool, &mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        let Some(svc) = self.service.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { svc.update_item(&id, update) })
                .await;
            let _ = this.update(cx, |s, cx| match res {
                Ok(()) => {
                    let msg = t(s.locale, "toast.saved");
                    s.push_toast(ToastTone::Success, msg, None, 2500, cx);
                    s.refresh(cx);
                    on_done(true, s, cx);
                }
                Err(err) => {
                    let msg = error_message(s.locale, &err);
                    s.push_toast(ToastTone::Error, msg, None, 4500, cx);
                    on_done(false, s, cx);
                }
            });
        })
        .detach();
    }

    pub fn trash_item(
        &mut self,
        id: String,
        on_done: impl FnOnce(bool, &mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        let Some(svc) = self.service.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { svc.trash_item(&id) })
                .await;
            let _ = this.update(cx, |s, cx| match res {
                Ok(()) => {
                    let msg = t(s.locale, "toast.trashed");
                    s.push_toast(ToastTone::Success, msg, None, 2500, cx);
                    s.refresh(cx);
                    on_done(true, s, cx);
                }
                Err(err) => {
                    let msg = error_message(s.locale, &err);
                    s.push_toast(ToastTone::Error, msg, None, 4500, cx);
                    on_done(false, s, cx);
                }
            });
        })
        .detach();
    }

    // ---- Import workflow ----

    pub fn add_paths(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        if paths.is_empty() {
            return;
        }
        cx.spawn(async move |this, cx| {
            let sources = cx
                .background_executor()
                .spawn(async move {
                    paths
                        .into_iter()
                        .map(|path| {
                            let kind = ForgetagService::classify_import_path(&path)
                                .unwrap_or("file")
                                .to_string();
                            let source = path.to_string_lossy().to_string();
                            let name = file_name_from_path(&source);
                            let title = name
                                .rsplit_once('.')
                                .map(|(stem, _)| if stem.is_empty() { name } else { stem })
                                .unwrap_or(name)
                                .to_string();
                            ImportSource {
                                kind,
                                source,
                                title,
                            }
                        })
                        .collect::<Vec<_>>()
                })
                .await;

            let _ = this.update(cx, |s, cx| {
                s.merge_import_sources(sources, cx);
            });
        })
        .detach();
    }

    pub fn merge_import_sources(&mut self, sources: Vec<ImportSource>, cx: &mut Context<Self>) {
        if sources.is_empty() {
            return;
        }
        self.import_duplicates.clear();
        match &mut self.import_draft {
            None => {
                self.import_draft = Some(ImportDraft {
                    sources,
                    date: today_iso(),
                    tags: String::new(),
                    description: String::new(),
                });
            }
            Some(draft) => {
                let known: HashSet<String> =
                    draft.sources.iter().map(|s| s.source.clone()).collect();
                for src in sources {
                    if !known.contains(&src.source) {
                        draft.sources.push(src);
                    }
                }
            }
        }
        cx.notify();
    }

    pub fn remove_import_source(&mut self, path: &str, cx: &mut Context<Self>) {
        self.import_duplicates.retain(|d| d.source != path);
        if let Some(draft) = &mut self.import_draft {
            draft.sources.retain(|s| s.source != path);
            if draft.sources.is_empty() {
                self.import_draft = None;
            }
        }
        cx.notify();
    }

    pub fn cancel_import(&mut self, cx: &mut Context<Self>) {
        if self.import_busy.is_some() {
            return;
        }
        self.import_draft = None;
        self.import_duplicates.clear();
        cx.notify();
    }

    pub fn commit_import(
        &mut self,
        mode: AddMode,
        title_override: Option<String>,
        date: String,
        tags: String,
        description: String,
        cx: &mut Context<Self>,
    ) {
        if self.import_busy.is_some() {
            return;
        }
        let Some(svc) = self.service.clone() else {
            return;
        };
        let Some(mut draft) = self.import_draft.clone() else {
            return;
        };
        draft.date = date;
        draft.tags = tags;
        draft.description = description;
        if let (Some(first), Some(title)) = (draft.sources.first_mut(), title_override) {
            first.title = title;
        }
        self.import_draft = Some(draft.clone());

        let duplicates = self.import_duplicates.clone();

        cx.spawn(async move |this, cx| {
            if mode == AddMode::Check {
                let _ = this.update(cx, |s, cx| {
                    s.import_busy = Some(ImportBusy::Checking);
                    cx.notify();
                });
                let paths: Vec<String> = draft.sources.iter().map(|s| s.source.clone()).collect();
                let svc_check = svc.clone();
                let found = cx
                    .background_executor()
                    .spawn(async move { svc_check.find_duplicates(&paths) })
                    .await;
                match found {
                    Ok(dups) if !dups.is_empty() => {
                        let _ = this.update(cx, |s, cx| {
                            s.import_duplicates = dups;
                            s.import_busy = None;
                            cx.notify();
                        });
                        return;
                    }
                    Err(err) => {
                        let _ = this.update(cx, |s, cx| {
                            s.import_busy = None;
                            let msg = error_message(s.locale, &err);
                            s.push_toast(ToastTone::Error, msg, None, 4500, cx);
                        });
                        return;
                    }
                    _ => {}
                }
            }

            let skipped: HashSet<String> = if mode == AddMode::Skip {
                duplicates.into_iter().map(|d| d.source).collect()
            } else {
                HashSet::new()
            };
            let queue: Vec<ImportSource> = draft
                .sources
                .iter()
                .filter(|s| !skipped.contains(&s.source))
                .cloned()
                .collect();

            let total = queue.len();
            let mut failed: Vec<ImportSource> = Vec::new();
            let mut last_error = String::new();
            let mut last_id: Option<String> = None;

            for (idx, src) in queue.into_iter().enumerate() {
                let _ = this.update(cx, |s, cx| {
                    s.import_busy = Some(ImportBusy::Copying {
                        current: idx + 1,
                        total,
                    });
                    cx.notify();
                });

                let req = ImportRequest {
                    kind: src.kind.clone(),
                    source: src.source.clone(),
                    title: if src.title.trim().is_empty() {
                        file_name_from_path(&src.source).to_string()
                    } else {
                        src.title.trim().to_string()
                    },
                    date: draft.date.clone(),
                    tags: draft.tags.clone(),
                    description: draft.description.clone(),
                };
                let svc_imp = svc.clone();
                let (prog_tx, prog_rx) = mpsc::channel::<TransferProgress>();

                // Forward transfer progress while copying
                let progress_poller = cx.spawn({
                    let this = this.clone();
                    async move |cx| {
                        let mut rx = prog_rx;
                        while let Some((next_rx, p)) = cx
                            .background_executor()
                            .spawn(async move { rx.recv().ok().map(|p| (rx, p)) })
                            .await
                        {
                            rx = next_rx;
                            let _ = this.update(cx, |s, cx| {
                                s.transfer = Some(p);
                                cx.notify();
                            });
                        }
                    }
                });

                let res = cx
                    .background_executor()
                    .spawn(async move {
                        svc_imp.import_item(req, |p| {
                            let _ = prog_tx.send(p);
                        })
                    })
                    .await;
                drop(progress_poller);

                match res {
                    Ok(id) => last_id = Some(id),
                    Err(err) => {
                        failed.push(src);
                        last_error = err;
                    }
                }
            }

            let added = total - failed.len();
            let _ = this.update(cx, |s, cx| {
                s.transfer = None;
                s.import_busy = None;
                s.import_duplicates.clear();
                if let Some(id) = last_id {
                    s.selected_id = Some(id);
                }
                if added > 0 {
                    let msg = plural(s.locale, "toast.added", added, &[]);
                    s.push_toast(ToastTone::Success, msg, None, 2800, cx);
                }
                if !failed.is_empty() {
                    let title = t_fmt(
                        s.locale,
                        "toast.failed",
                        &[("count", &failed.len().to_string())],
                    );
                    let body = error_message(s.locale, &last_error);
                    s.import_draft = Some(ImportDraft {
                        sources: failed,
                        ..draft
                    });
                    s.push_toast(ToastTone::Error, title, Some(body), 5000, cx);
                } else {
                    s.import_draft = None;
                }
                s.refresh(cx);
            });
        })
        .detach();
    }

    // ---- Backup & OCR & Updates ----

    pub fn export_library(&mut self, destination: PathBuf, cx: &mut Context<Self>) {
        if self.transferring {
            return;
        }
        let Some(svc) = self.service.clone() else {
            return;
        };
        self.transferring = true;
        cx.notify();

        cx.spawn(async move |this, cx| {
            let (prog_tx, prog_rx) = mpsc::channel::<TransferProgress>();
            let poller = cx.spawn({
                let this = this.clone();
                async move |cx| {
                    let mut rx = prog_rx;
                    while let Some((next_rx, p)) = cx
                        .background_executor()
                        .spawn(async move { rx.recv().ok().map(|p| (rx, p)) })
                        .await
                    {
                        rx = next_rx;
                        let _ = this.update(cx, |s, cx| {
                            s.transfer = Some(p);
                            cx.notify();
                        });
                    }
                }
            });

            let res = cx
                .background_executor()
                .spawn(async move {
                    svc.export_library(&destination, |p| {
                        let _ = prog_tx.send(p);
                    })
                })
                .await;
            drop(poller);

            let _ = this.update(cx, |s, cx| {
                s.transfer = None;
                s.transferring = false;
                match res {
                    Ok(result) => {
                        let msg = t_fmt(
                            s.locale,
                            "toast.exported",
                            &[("count", &result.item_count.to_string())],
                        );
                        s.push_toast(ToastTone::Success, msg, None, 3200, cx);
                    }
                    Err(err) => {
                        let msg = error_message(s.locale, &err);
                        s.push_toast(ToastTone::Error, msg, None, 5000, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn import_library_archive(&mut self, source: PathBuf, cx: &mut Context<Self>) {
        if self.transferring {
            return;
        }
        let Some(svc) = self.service.clone() else {
            return;
        };
        self.transferring = true;
        cx.notify();

        cx.spawn(async move |this, cx| {
            let (prog_tx, prog_rx) = mpsc::channel::<TransferProgress>();
            let poller = cx.spawn({
                let this = this.clone();
                async move |cx| {
                    let mut rx = prog_rx;
                    while let Some((next_rx, p)) = cx
                        .background_executor()
                        .spawn(async move { rx.recv().ok().map(|p| (rx, p)) })
                        .await
                    {
                        rx = next_rx;
                        let _ = this.update(cx, |s, cx| {
                            s.transfer = Some(p);
                            cx.notify();
                        });
                    }
                }
            });

            let res = cx
                .background_executor()
                .spawn(async move {
                    svc.import_library_archive(&source, |p| {
                        let _ = prog_tx.send(p);
                    })
                })
                .await;
            drop(poller);

            let _ = this.update(cx, |s, cx| {
                s.transfer = None;
                s.transferring = false;
                match res {
                    Ok(result) => {
                        let title = t_fmt(
                            s.locale,
                            "toast.imported",
                            &[("count", &result.item_count.to_string())],
                        );
                        let body = if result.skipped_count > 0 {
                            Some(t_fmt(
                                s.locale,
                                "toast.importSkipped",
                                &[("skipped", &result.skipped_count.to_string())],
                            ))
                        } else {
                            None
                        };
                        s.push_toast(ToastTone::Success, title, body, 3500, cx);
                        s.refresh(cx);
                    }
                    Err(err) => {
                        let msg = error_message(s.locale, &err);
                        s.push_toast(ToastTone::Error, msg, None, 5000, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn load_ocr_settings(&mut self, cx: &mut Context<Self>) {
        let Some(svc) = self.service.clone() else {
            return;
        };
        self.ocr_loading = true;
        cx.notify();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { svc.ocr_settings() })
                .await;
            let _ = this.update(cx, |s, cx| {
                s.ocr_loading = false;
                match res {
                    Ok(settings) => s.ocr_settings = Some(settings),
                    Err(err) => {
                        let msg = error_message(s.locale, &err);
                        s.push_toast(ToastTone::Error, msg, None, 4500, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn apply_ocr_settings(
        &mut self,
        enabled: bool,
        selected: Vec<String>,
        cx: &mut Context<Self>,
    ) {
        let Some(svc) = self.service.clone() else {
            return;
        };
        if let Some(curr) = &mut self.ocr_settings {
            curr.enabled = enabled;
            curr.selected = selected.clone();
            cx.notify();
        }
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { svc.set_ocr_settings(enabled, selected) })
                .await;
            if let Err(err) = res {
                let _ = this.update(cx, |s, cx| {
                    let msg = error_message(s.locale, &err);
                    s.push_toast(ToastTone::Error, msg, None, 4500, cx);
                    s.load_ocr_settings(cx);
                });
            }
        })
        .detach();
    }

    pub fn reindex_library(&mut self, cx: &mut Context<Self>) {
        let Some(svc) = self.service.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { svc.reindex_library() })
                .await;
            let _ = this.update(cx, |s, cx| match res {
                Ok(()) => {
                    let msg = t(s.locale, "toast.reindex");
                    s.push_toast(ToastTone::Info, msg, None, 2500, cx);
                    s.load_ocr_settings(cx);
                }
                Err(err) => {
                    let msg = error_message(s.locale, &err);
                    s.push_toast(ToastTone::Error, msg, None, 4500, cx);
                }
            });
        })
        .detach();
    }

    pub fn check_updates(&mut self, cx: &mut Context<Self>) {
        self.update_status = UpdateStatus::Checking;
        cx.notify();
        let version = env!("CARGO_PKG_VERSION").to_string();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { check_for_update(&version) })
                .await;
            let _ = this.update(cx, |s, cx| {
                s.update_status = match res {
                    Ok(status) => status,
                    Err(_) => UpdateStatus::Error(t(s.locale, "error.update").to_string()),
                };
                cx.notify();
            });
        })
        .detach();
    }

    pub fn open_external_url(&mut self, url: String, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { ForgetagService::open_external_url(&url) })
                .await;
            if let Err(err) = res {
                let _ = this.update(cx, |s, cx| {
                    let msg = error_message(s.locale, &err);
                    s.push_toast(ToastTone::Error, msg, None, 4500, cx);
                });
            }
        })
        .detach();
    }
}

/// Sniffs actual image magic bytes first (so e.g. a WebP or JPEG saved with a `.png`
/// extension still decodes cleanly), falling back to the extension-derived MIME type.
fn detect_image_format(bytes: &[u8], mime: Option<&str>) -> ImageFormat {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        return ImageFormat::Png;
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return ImageFormat::Jpeg;
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return ImageFormat::Webp;
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return ImageFormat::Gif;
    }
    if bytes.starts_with(b"BM") {
        return ImageFormat::Bmp;
    }
    if bytes.starts_with(b"II*\0") || bytes.starts_with(b"MM\0*") {
        return ImageFormat::Tiff;
    }

    match mime {
        Some("image/jpeg") => ImageFormat::Jpeg,
        Some("image/webp") => ImageFormat::Webp,
        Some("image/gif") => ImageFormat::Gif,
        Some("image/bmp") => ImageFormat::Bmp,
        Some("image/tiff") => ImageFormat::Tiff,
        _ => ImageFormat::Png,
    }
}
