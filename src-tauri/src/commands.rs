//! Tauri IPC surface. Commands that touch the disk run off the main thread.

use crate::{
    library::{is_archive_path, ImportRequest, ItemUpdate, Library, LibraryTransfer, ScanReport},
    reveal, worker,
};
use forgetag_core::ForgetagError;
use forgetag_db::{Catalog, ItemInput, ItemRow};
use forgetag_indexer::extract::{self, FileClass, Listing, OcrAvailability};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::{mpsc::Sender, Mutex, MutexGuard},
    time::{Duration, Instant},
};
use tauri::{ipc::Response, AppHandle, Emitter, State};

const TEXT_PREVIEW_BYTES: u64 = 64 * 1024;
const LISTING_PREVIEW_ENTRIES: usize = 200;
const MAX_IMAGE_PREVIEW_BYTES: u64 = 32 * 1024 * 1024;
const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);

type CommandResult<T> = Result<T, String>;

pub struct AppState {
    pub library: Library,
    pub catalog: Mutex<Catalog>,
    pub indexer: Sender<()>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTarget {
    os: String,
    arch: String,
    package_kind: String,
    extension: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemDto {
    id: String,
    kind: String,
    source: String,
    title: String,
    date: String,
    tags: String,
    description: String,
    managed_path: String,
    created_at: i64,
    size: Option<u64>,
    index_state: String,
    index_error: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TagDto {
    name: String,
    count: u32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySnapshot {
    items: Vec<ItemDto>,
    tags: Vec<TagDto>,
    issues: Vec<String>,
    pending: u32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchHitDto {
    id: String,
    snippet: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateDto {
    source: String,
    item_id: String,
    title: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemPreview {
    preview_type: &'static str,
    mime: Option<&'static str>,
    text: Option<String>,
    truncated: bool,
    listing: Option<Listing>,
    extracted: String,
    ocr: String,
    needs_pdf_tools: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OcrSettings {
    #[serde(flatten)]
    availability: OcrAvailability,
    enabled: bool,
    selected: Vec<String>,
    pending: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct TransferProgress {
    label: String,
    done: u64,
    total: u64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OcrSettingsInput {
    enabled: bool,
    languages: Vec<String>,
}

fn message(err: ForgetagError) -> String {
    match err {
        ForgetagError::InvalidArgument(text)
        | ForgetagError::NotFound(text)
        | ForgetagError::PermissionDenied(text)
        | ForgetagError::LibraryOffline(text)
        | ForgetagError::Internal(text) => text,
    }
}

impl AppState {
    fn catalog(&self) -> CommandResult<MutexGuard<'_, Catalog>> {
        self.catalog
            .lock()
            .map_err(|_| "Catalog is unavailable.".to_string())
    }

    /// Scans the item folders into the catalog while holding its lock, so
    /// concurrent refreshes cannot assign different repaired IDs.
    fn refresh(&self) -> CommandResult<Vec<String>> {
        let mut catalog = self.catalog()?;
        let report = self.library.scan().map_err(message)?;
        let issues = sync_report(&mut catalog, report)?;
        if catalog.pending_count().map_err(message)? > 0 {
            let _ = self.indexer.send(());
        }
        Ok(issues)
    }

    fn item(&self, id: &str) -> CommandResult<ItemRow> {
        self.catalog()?.item(id).map_err(message)
    }
}

fn sync_report(catalog: &mut Catalog, report: ScanReport) -> CommandResult<Vec<String>> {
    let inputs = report
        .items
        .into_iter()
        .map(|item| ItemInput {
            id: item.metadata.id,
            kind: item.metadata.kind,
            source: item.metadata.source,
            title: item.metadata.title,
            date: item.metadata.date,
            tags: item.metadata.tags,
            description: item.metadata.description,
            managed_path: item.metadata.managed_path,
            item_dir: item.item_dir.to_string_lossy().to_string(),
            created_at: item.metadata.created_at,
            content_stamp: item.content_stamp,
        })
        .collect::<Vec<_>>();
    catalog.sync(&inputs).map_err(message)?;
    Ok(report.issues)
}

fn to_dto(row: ItemRow) -> ItemDto {
    ItemDto {
        id: row.item.id,
        kind: row.item.kind,
        source: row.item.source,
        title: row.item.title,
        date: row.item.date,
        tags: row.item.tags,
        description: row.item.description,
        managed_path: row.item.managed_path,
        created_at: row.item.created_at,
        size: row.content_size,
        index_state: row.index_state,
        index_error: row.index_error,
    }
}

fn progress_emitter(app: &AppHandle, label: &str) -> impl Fn(u64, u64) {
    let app = app.clone();
    let label = label.to_string();
    let last = Mutex::new(None::<Instant>);

    move |done, total| {
        let Ok(mut last) = last.lock() else {
            return;
        };
        if done < total && last.is_some_and(|time| time.elapsed() < PROGRESS_INTERVAL) {
            return;
        }
        *last = Some(Instant::now());
        let _ = app.emit(
            "transfer-progress",
            TransferProgress {
                label: label.clone(),
                done,
                total,
            },
        );
    }
}

#[tauri::command(async)]
pub fn classify_import_path(path: String) -> CommandResult<String> {
    let path = PathBuf::from(path);

    if !path.exists() {
        return Err("Dropped path does not exist.".to_string());
    }

    Ok(if path.is_dir() {
        "folder"
    } else if is_archive_path(&path) {
        "archive"
    } else {
        "file"
    }
    .to_string())
}

#[tauri::command(async)]
pub fn list_items(state: State<'_, AppState>) -> CommandResult<LibrarySnapshot> {
    let issues = state.refresh()?;
    let catalog = state.catalog()?;

    Ok(LibrarySnapshot {
        items: catalog
            .items()
            .map_err(message)?
            .into_iter()
            .map(to_dto)
            .collect(),
        tags: catalog
            .tags()
            .map_err(message)?
            .into_iter()
            .map(|tag| TagDto {
                name: tag.name,
                count: tag.count,
            })
            .collect(),
        issues,
        pending: catalog.pending_count().map_err(message)?,
    })
}

#[tauri::command(async)]
pub fn search_items(
    state: State<'_, AppState>,
    query: String,
    tags: Vec<String>,
) -> CommandResult<Vec<SearchHitDto>> {
    Ok(state
        .catalog()?
        .search(&query, &tags)
        .map_err(message)?
        .into_iter()
        .map(|hit| SearchHitDto {
            id: hit.id,
            snippet: hit.snippet,
        })
        .collect())
}

#[tauri::command(async)]
pub fn find_duplicates(
    state: State<'_, AppState>,
    paths: Vec<String>,
) -> CommandResult<Vec<DuplicateDto>> {
    let mut duplicates = Vec::new();

    for source in paths {
        let path = PathBuf::from(&source);
        let Ok(size) = extract::tree_size(&path) else {
            continue;
        };
        let candidates = state
            .catalog()?
            .duplicate_candidates(size)
            .map_err(message)?;
        if candidates.is_empty() {
            continue;
        }
        let Ok((hash, _)) = extract::hash_path(&path) else {
            continue;
        };

        let found = candidates.into_iter().find(|candidate| {
            candidate.content_hash.as_deref().map_or_else(
                || {
                    extract::hash_path(Path::new(&candidate.item.managed_path))
                        .is_ok_and(|(other, _)| other == hash)
                },
                |other| other == hash,
            )
        });

        if let Some(found) = found {
            duplicates.push(DuplicateDto {
                source,
                item_id: found.item.id,
                title: found.item.title,
            });
        }
    }

    Ok(duplicates)
}

#[tauri::command(async)]
pub fn import_item(
    app: AppHandle,
    state: State<'_, AppState>,
    request: ImportRequest,
) -> CommandResult<String> {
    let label = Path::new(&request.source)
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| request.title.clone());
    let progress = progress_emitter(&app, &label);
    let item = state
        .library
        .import_item(request, &progress)
        .map_err(message)?;
    state.refresh()?;
    Ok(item.id)
}

#[tauri::command(async)]
pub fn update_item(
    state: State<'_, AppState>,
    id: String,
    update: ItemUpdate,
) -> CommandResult<()> {
    let row = state.item(&id)?;
    state
        .library
        .update_item(Path::new(&row.item.item_dir), update)
        .map_err(message)?;
    state.refresh().map(|_| ())
}

#[tauri::command(async)]
pub fn trash_item(state: State<'_, AppState>, id: String) -> CommandResult<()> {
    let row = state.item(&id)?;
    state
        .library
        .trash_item(Path::new(&row.item.item_dir))
        .map_err(message)?;
    state.refresh().map(|_| ())
}

#[tauri::command(async)]
pub fn reveal_item(state: State<'_, AppState>, id: String) -> CommandResult<()> {
    let row = state.item(&id)?;
    reveal::show(Path::new(&row.item.managed_path)).map_err(message)
}

#[tauri::command(async)]
pub fn item_preview(state: State<'_, AppState>, id: String) -> CommandResult<ItemPreview> {
    let row = state.item(&id)?;
    let (extracted, ocr) = state.catalog()?.content(&id).map_err(message)?;
    let path = PathBuf::from(&row.item.managed_path);
    let mut preview = ItemPreview {
        preview_type: "none",
        mime: None,
        text: None,
        truncated: false,
        listing: None,
        extracted: String::new(),
        ocr,
        needs_pdf_tools: false,
    };

    if path.is_dir() {
        preview.preview_type = "folder";
        preview.listing =
            Some(extract::list_folder(&path, LISTING_PREVIEW_ENTRIES).map_err(message)?);
        return Ok(preview);
    }

    match extract::classify(&path) {
        FileClass::Image => {
            preview.preview_type = "image";
            preview.mime = image_mime(&path);
        }
        FileClass::Pdf => {
            preview.preview_type = "pdf";
            preview.mime = Some("image/png");
            preview.needs_pdf_tools = !extract::ocr_availability().pdf_tools;
            preview.extracted = extracted;
        }
        FileClass::Text => {
            let (text, truncated) = extract::read_text(&path, TEXT_PREVIEW_BYTES)?;
            preview.preview_type = "text";
            preview.text = Some(text);
            preview.truncated = truncated;
        }
        FileClass::Archive => {
            preview.preview_type = "archive";
            preview.listing = extract::list_archive(&path, LISTING_PREVIEW_ENTRIES).ok();
        }
        FileClass::Other => {}
    }

    Ok(preview)
}

#[tauri::command(async)]
pub fn item_image(state: State<'_, AppState>, id: String) -> CommandResult<Response> {
    let row = state.item(&id)?;
    let path = PathBuf::from(&row.item.managed_path);

    let bytes = match extract::classify(&path) {
        FileClass::Pdf => extract::render_pdf_page(&path)
            .ok_or_else(|| "PDF preview is unavailable.".to_string())?,
        FileClass::Image => {
            let size = std::fs::metadata(&path)
                .map_err(|err| format!("Failed to read image: {err}"))?
                .len();
            if size > MAX_IMAGE_PREVIEW_BYTES {
                return Err("Image is too large to preview.".to_string());
            }
            std::fs::read(&path).map_err(|err| format!("Failed to read image: {err}"))?
        }
        _ => return Err("This item has no image preview.".to_string()),
    };

    Ok(Response::new(bytes))
}

fn image_mime(path: &Path) -> Option<&'static str> {
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    match extension.as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "webp" => Some("image/webp"),
        "gif" => Some("image/gif"),
        "bmp" => Some("image/bmp"),
        "tif" | "tiff" => Some("image/tiff"),
        _ => None,
    }
}

#[tauri::command(async)]
pub fn export_library(
    app: AppHandle,
    state: State<'_, AppState>,
    destination: String,
) -> CommandResult<LibraryTransfer> {
    let progress = progress_emitter(&app, "Library backup");
    state
        .library
        .export(Path::new(&destination), &progress)
        .map_err(message)
}

#[tauri::command(async)]
pub fn import_library_archive(
    app: AppHandle,
    state: State<'_, AppState>,
    source: String,
) -> CommandResult<LibraryTransfer> {
    let progress = progress_emitter(&app, "Library restore");
    let result = state
        .library
        .restore(Path::new(&source), &progress)
        .map_err(message)?;
    state.refresh()?;
    Ok(result)
}

#[tauri::command(async)]
pub fn ocr_settings(state: State<'_, AppState>) -> CommandResult<OcrSettings> {
    let availability = extract::ocr_availability();
    let catalog = state.catalog()?;
    let (enabled, selected) =
        worker::stored_ocr_settings(&catalog, &availability.languages).map_err(message)?;

    Ok(OcrSettings {
        availability,
        enabled,
        selected,
        pending: catalog.pending_count().map_err(message)?,
    })
}

#[tauri::command(async)]
pub fn set_ocr_settings(
    state: State<'_, AppState>,
    settings: OcrSettingsInput,
) -> CommandResult<()> {
    let installed = extract::ocr_availability().languages;
    if settings
        .languages
        .iter()
        .any(|language| !installed.contains(language))
    {
        return Err("Selected OCR language is not installed.".to_string());
    }
    if settings.enabled && settings.languages.is_empty() {
        return Err("Select at least one OCR language.".to_string());
    }

    {
        let catalog = state.catalog()?;
        catalog
            .set_setting(
                worker::OCR_ENABLED,
                if settings.enabled { "1" } else { "0" },
            )
            .map_err(message)?;
        catalog
            .set_setting(worker::OCR_LANGUAGES, &settings.languages.join("+"))
            .map_err(message)?;
    }

    let _ = state.indexer.send(());
    Ok(())
}

#[tauri::command(async)]
pub fn reindex_library(state: State<'_, AppState>) -> CommandResult<()> {
    state.catalog()?.requeue_all().map_err(message)?;
    let _ = state.indexer.send(());
    Ok(())
}

#[tauri::command(async)]
pub fn open_external_url(url: String) -> CommandResult<()> {
    if !is_allowed_url(&url) {
        return Err("External URL is not allowed.".to_string());
    }

    tauri_plugin_opener::open_url(url, None::<&str>)
        .map_err(|err| format!("Failed to open URL: {err}"))
}

fn is_allowed_url(url: &str) -> bool {
    const REPOSITORY: &str = "https://github.com/noirlang/forgetag";
    let releases = format!("{REPOSITORY}/releases/");

    matches!(
        url,
        "https://github.com/noirlang"
            | "https://github.com/noirlang/"
            | "https://github.com/noirlang/forgetag"
            | "https://github.com/noirlang/forgetag/"
            | "https://github.com/noirlang/forgetag/releases"
    ) || (url.starts_with(&releases)
        && !url.contains("..")
        && !url.contains('\\')
        && url.chars().all(|character| !character.is_control()))
}

#[tauri::command]
pub fn update_target() -> UpdateTarget {
    let os = std::env::consts::OS.to_string();
    let arch = normalized_arch().to_string();
    let package_kind = match os.as_str() {
        "linux" => detect_linux_package_kind().to_string(),
        "macos" => "dmg".to_string(),
        "windows" => "msi".to_string(),
        _ => "unknown".to_string(),
    };
    let extension = match package_kind.as_str() {
        "appimage" => "AppImage",
        "deb" => "deb",
        "rpm" => "rpm",
        "dmg" => "dmg",
        "msi" => "msi",
        _ => "",
    }
    .to_string();

    UpdateTarget {
        os,
        arch,
        package_kind,
        extension,
    }
}

fn normalized_arch() -> &'static str {
    match std::env::consts::ARCH {
        "x86_64" => "x86_64",
        "aarch64" => "aarch64",
        "arm" => "armv7",
        other => other,
    }
}

fn detect_linux_package_kind() -> &'static str {
    if std::env::var_os("APPIMAGE").is_some() {
        return "appimage";
    }

    let os_release = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
    let normalized = os_release.to_lowercase();

    if normalized.contains("id=fedora")
        || normalized.contains("id=\"fedora\"")
        || normalized.contains("id_like=\"rhel")
        || normalized.contains("id_like=rhel")
        || normalized.contains("opensuse")
        || normalized.contains("suse")
    {
        return "rpm";
    }

    if normalized.contains("id=debian")
        || normalized.contains("id=\"debian\"")
        || normalized.contains("id=ubuntu")
        || normalized.contains("id=\"ubuntu\"")
        || normalized.contains("id_like=debian")
        || normalized.contains("id_like=\"debian")
    {
        return "deb";
    }

    "appimage"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn external_urls_stay_on_project_pages() {
        assert!(is_allowed_url("https://github.com/noirlang/forgetag"));
        assert!(is_allowed_url(
            "https://github.com/noirlang/forgetag/releases/download/v1/forgetag.deb"
        ));
        assert!(!is_allowed_url(
            "https://github.com/noirlang/forgetag/releases.evil"
        ));
        assert!(!is_allowed_url(
            "https://github.com/noirlang/forgetag/releases/../../../other"
        ));
        assert!(!is_allowed_url("file:///etc/passwd"));
    }
}
