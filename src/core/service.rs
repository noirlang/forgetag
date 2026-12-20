//! Pure Rust application service layer (replaces Tauri IPC commands).
//! All methods are safe to call on background threads without blocking the GPUI main thread.

use crate::core::{
    library::{is_archive_path, ImportRequest, ItemUpdate, Library, LibraryTransfer, ScanReport},
    reveal,
    worker::{self, WorkerEvent},
};
use forgetag_core::ForgetagError;
use forgetag_db::{Catalog, ItemInput, ItemRow};
use forgetag_indexer::extract::{self, FileClass, Listing, OcrAvailability};
use std::{
    path::{Path, PathBuf},
    sync::{
        mpsc::{self, Receiver, Sender},
        Mutex, MutexGuard,
    },
    time::{Duration, Instant},
};

const TEXT_PREVIEW_BYTES: u64 = 64 * 1024;
const LISTING_PREVIEW_ENTRIES: usize = 200;
const MAX_IMAGE_PREVIEW_BYTES: u64 = 32 * 1024 * 1024;
const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);

pub type ServiceResult<T> = Result<T, String>;

#[derive(Debug, Clone)]
pub struct UpdateTarget {
    pub os: String,
    pub arch: String,
    pub package_kind: String,
    pub extension: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryItem {
    pub id: String,
    pub kind: String,
    pub source: String,
    pub title: String,
    pub date: String,
    pub tags: String,
    pub description: String,
    pub managed_path: String,
    pub created_at: i64,
    pub size: Option<u64>,
    pub index_state: String,
    pub index_error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagCount {
    pub name: String,
    pub count: u32,
}

#[derive(Debug, Clone, Default)]
pub struct LibrarySnapshot {
    pub items: Vec<LibraryItem>,
    pub tags: Vec<TagCount>,
    pub issues: Vec<String>,
    pub pending: u32,
}

#[derive(Debug, Clone)]
pub struct SearchHit {
    pub id: String,
    pub snippet: Option<String>,
}

#[derive(Debug, Clone)]
pub struct DuplicateMatch {
    pub source: String,
    pub item_id: String,
    pub title: String,
}

#[derive(Debug, Clone)]
pub struct ItemPreview {
    pub preview_type: &'static str,
    pub mime: Option<&'static str>,
    pub text: Option<String>,
    pub truncated: bool,
    pub listing: Option<Listing>,
    pub extracted: String,
    pub ocr: String,
    pub needs_pdf_tools: bool,
}

#[derive(Debug, Clone)]
pub struct OcrSettings {
    pub available: bool,
    pub version: Option<String>,
    pub languages: Vec<String>,
    pub pdf_tools: bool,
    pub enabled: bool,
    pub selected: Vec<String>,
    pub pending: u32,
}

#[derive(Debug, Clone)]
pub struct TransferProgress {
    pub label: String,
    pub done: u64,
    pub total: u64,
}

pub struct ForgetagService {
    pub library: Library,
    catalog: Mutex<Catalog>,
    indexer: Sender<()>,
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

pub fn app_local_data_dir() -> ServiceResult<PathBuf> {
    let base = dirs::data_local_dir()
        .or_else(dirs::data_dir)
        .ok_or_else(|| "Could not determine application data directory.".to_string())?;
    let dir = base.join("com.noirlang.forgetag");
    std::fs::create_dir_all(&dir)
        .map_err(|err| format!("Failed to create application data directory: {err}"))?;
    Ok(dir)
}

impl ForgetagService {
    pub fn open_default() -> ServiceResult<(Self, Receiver<WorkerEvent>)> {
        let home = crate::core::library::home_dir().map_err(message)?;
        let library = Library::new(&home).map_err(message)?;
        let catalog_path = app_local_data_dir()?.join("catalog.db");
        Self::open_at(library, catalog_path)
    }

    pub fn open_at(
        library: Library,
        catalog_path: PathBuf,
    ) -> ServiceResult<(Self, Receiver<WorkerEvent>)> {
        let catalog = Catalog::open_or_rebuild(&catalog_path).map_err(message)?;
        let (indexer, wake) = mpsc::channel();
        let (events_tx, events_rx) = mpsc::channel();
        worker::spawn(catalog_path, wake, events_tx);
        let _ = indexer.send(());

        Ok((
            Self {
                library,
                catalog: Mutex::new(catalog),
                indexer,
            },
            events_rx,
        ))
    }

    fn catalog(&self) -> ServiceResult<MutexGuard<'_, Catalog>> {
        self.catalog
            .lock()
            .map_err(|_| "Catalog is unavailable.".to_string())
    }

    fn refresh(&self) -> ServiceResult<Vec<String>> {
        let mut catalog = self.catalog()?;
        let report = self.library.scan().map_err(message)?;
        let issues = sync_report(&mut catalog, report)?;
        if catalog.pending_count().map_err(message)? > 0 {
            let _ = self.indexer.send(());
        }
        Ok(issues)
    }

    fn item(&self, id: &str) -> ServiceResult<ItemRow> {
        self.catalog()?.item(id).map_err(message)
    }

    pub fn classify_import_path(path: &Path) -> ServiceResult<&'static str> {
        if !path.exists() {
            return Err("Dropped path does not exist.".to_string());
        }

        Ok(if path.is_dir() {
            "folder"
        } else if is_archive_path(path) {
            "archive"
        } else {
            "file"
        })
    }

    pub fn list_items(&self) -> ServiceResult<LibrarySnapshot> {
        let issues = self.refresh()?;
        let catalog = self.catalog()?;

        Ok(LibrarySnapshot {
            items: catalog
                .items()
                .map_err(message)?
                .into_iter()
                .map(to_item)
                .collect(),
            tags: catalog
                .tags()
                .map_err(message)?
                .into_iter()
                .map(|tag| TagCount {
                    name: tag.name,
                    count: tag.count,
                })
                .collect(),
            issues,
            pending: catalog.pending_count().map_err(message)?,
        })
    }

    pub fn search_items(&self, query: &str, tags: &[String]) -> ServiceResult<Vec<SearchHit>> {
        Ok(self
            .catalog()?
            .search(query, tags)
            .map_err(message)?
            .into_iter()
            .map(|hit| SearchHit {
                id: hit.id,
                snippet: hit.snippet,
            })
            .collect())
    }

    pub fn find_duplicates(&self, paths: &[String]) -> ServiceResult<Vec<DuplicateMatch>> {
        let mut duplicates = Vec::new();

        for source in paths {
            let path = PathBuf::from(source);
            let Ok(size) = extract::tree_size(&path) else {
                continue;
            };
            let candidates = self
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
                duplicates.push(DuplicateMatch {
                    source: source.clone(),
                    item_id: found.item.id,
                    title: found.item.title,
                });
            }
        }

        Ok(duplicates)
    }

    pub fn import_item<F>(&self, request: ImportRequest, on_progress: F) -> ServiceResult<String>
    where
        F: Fn(TransferProgress),
    {
        let label = Path::new(&request.source)
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| request.title.clone());
        let progress = throttled_progress(&label, on_progress);
        let item = self
            .library
            .import_item(request, &progress)
            .map_err(message)?;
        self.refresh()?;
        Ok(item.id)
    }

    pub fn update_item(&self, id: &str, update: ItemUpdate) -> ServiceResult<()> {
        let row = self.item(id)?;
        self.library
            .update_item(Path::new(&row.item.item_dir), update)
            .map_err(message)?;
        self.refresh().map(|_| ())
    }

    pub fn trash_item(&self, id: &str) -> ServiceResult<()> {
        let row = self.item(id)?;
        self.library
            .trash_item(Path::new(&row.item.item_dir))
            .map_err(message)?;
        self.refresh().map(|_| ())
    }

    pub fn reveal_item(&self, id: &str) -> ServiceResult<()> {
        let row = self.item(id)?;
        reveal::show(Path::new(&row.item.managed_path)).map_err(message)
    }

    pub fn item_preview(&self, id: &str) -> ServiceResult<ItemPreview> {
        let row = self.item(id)?;
        let (extracted, ocr) = self.catalog()?.content(id).map_err(message)?;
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

    pub fn item_image(&self, id: &str) -> ServiceResult<(Vec<u8>, Option<&'static str>)> {
        let row = self.item(id)?;
        let path = PathBuf::from(&row.item.managed_path);

        match extract::classify(&path) {
            FileClass::Pdf => {
                let bytes = extract::render_pdf_page(&path)
                    .ok_or_else(|| "PDF preview is unavailable.".to_string())?;
                Ok((bytes, Some("image/png")))
            }
            FileClass::Image => {
                let size = std::fs::metadata(&path)
                    .map_err(|err| format!("Failed to read image: {err}"))?
                    .len();
                if size > MAX_IMAGE_PREVIEW_BYTES {
                    return Err("Image is too large to preview.".to_string());
                }
                let bytes =
                    std::fs::read(&path).map_err(|err| format!("Failed to read image: {err}"))?;
                Ok((bytes, image_mime(&path)))
            }
            _ => Err("This item has no image preview.".to_string()),
        }
    }

    pub fn export_library<F>(
        &self,
        destination: &Path,
        on_progress: F,
    ) -> ServiceResult<LibraryTransfer>
    where
        F: Fn(TransferProgress),
    {
        let progress = throttled_progress("Library backup", on_progress);
        self.library.export(destination, &progress).map_err(message)
    }

    pub fn import_library_archive<F>(
        &self,
        source: &Path,
        on_progress: F,
    ) -> ServiceResult<LibraryTransfer>
    where
        F: Fn(TransferProgress),
    {
        let progress = throttled_progress("Library restore", on_progress);
        let result = self.library.restore(source, &progress).map_err(message)?;
        self.refresh()?;
        Ok(result)
    }

    pub fn ocr_settings(&self) -> ServiceResult<OcrSettings> {
        let availability: OcrAvailability = extract::ocr_availability();
        let catalog = self.catalog()?;
        let (enabled, selected) =
            worker::stored_ocr_settings(&catalog, &availability.languages).map_err(message)?;

        Ok(OcrSettings {
            available: availability.available,
            version: availability.version,
            languages: availability.languages,
            pdf_tools: availability.pdf_tools,
            enabled,
            selected,
            pending: catalog.pending_count().map_err(message)?,
        })
    }

    pub fn set_ocr_settings(&self, enabled: bool, languages: Vec<String>) -> ServiceResult<()> {
        let installed = extract::ocr_availability().languages;
        if languages
            .iter()
            .any(|language| !installed.contains(language))
        {
            return Err("Selected OCR language is not installed.".to_string());
        }
        if enabled && languages.is_empty() {
            return Err("Select at least one OCR language.".to_string());
        }

        {
            let catalog = self.catalog()?;
            catalog
                .set_setting(worker::OCR_ENABLED, if enabled { "1" } else { "0" })
                .map_err(message)?;
            catalog
                .set_setting(worker::OCR_LANGUAGES, &languages.join("+"))
                .map_err(message)?;
        }

        let _ = self.indexer.send(());
        Ok(())
    }

    pub fn reindex_library(&self) -> ServiceResult<()> {
        self.catalog()?.requeue_all().map_err(message)?;
        let _ = self.indexer.send(());
        Ok(())
    }

    pub fn open_external_url(url: &str) -> ServiceResult<()> {
        if !is_allowed_url(url) {
            return Err("External URL is not allowed.".to_string());
        }
        reveal::open_url(url).map_err(message)
    }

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
}

fn throttled_progress<F>(label: &str, on_progress: F) -> impl Fn(u64, u64)
where
    F: Fn(TransferProgress),
{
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
        on_progress(TransferProgress {
            label: label.clone(),
            done,
            total,
        });
    }
}

fn sync_report(catalog: &mut Catalog, report: ScanReport) -> ServiceResult<Vec<String>> {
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

fn to_item(row: ItemRow) -> LibraryItem {
    LibraryItem {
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

pub fn is_allowed_url(url: &str) -> bool {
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
