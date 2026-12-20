//! The managed library on disk: item folders with a portable `metadata.json`.

use forgetag_core::{ForgetagError, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs::{self, File},
    io::{self, Read, Seek, Write},
    path::{Component, Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use uuid::Uuid;
use zip::{write::SimpleFileOptions, CompressionMethod, ZipArchive, ZipWriter};

const METADATA_FILE: &str = "metadata.json";
const RESERVED_SOURCE_NAME: &str = "metadata-source.json";
const STAGING_PREFIX: &str = ".staging-";
const MAX_SAFE_NAME_BYTES: usize = 180;
const COPY_BUFFER_BYTES: usize = 1024 * 1024;
const ZIP32_LIMIT: u64 = u32::MAX as u64;

pub type Progress<'a> = &'a dyn Fn(u64, u64);

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportRequest {
    pub kind: String,
    pub source: String,
    pub title: String,
    pub date: String,
    pub tags: String,
    pub description: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemUpdate {
    pub title: String,
    pub date: String,
    pub tags: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemMetadata {
    pub id: String,
    pub kind: String,
    pub source: String,
    pub title: String,
    pub date: String,
    pub tags: String,
    pub description: String,
    pub managed_path: String,
    #[serde(default)]
    pub created_at: i64,
}

#[derive(Debug, Clone)]
pub struct ScannedItem {
    pub metadata: ItemMetadata,
    pub item_dir: PathBuf,
    pub content_stamp: String,
}

#[derive(Debug, Default)]
pub struct ScanReport {
    pub items: Vec<ScannedItem>,
    pub issues: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryTransfer {
    pub path: String,
    pub item_count: usize,
    pub skipped_count: usize,
}

#[derive(Debug, Clone)]
pub struct Library {
    primary: PathBuf,
    legacy: PathBuf,
}

/// Removes a partially written path unless the operation completed.
struct CleanupGuard {
    path: PathBuf,
    armed: bool,
}

impl CleanupGuard {
    fn new(path: PathBuf) -> Self {
        Self { path, armed: true }
    }

    fn disarm(&mut self) {
        self.armed = false;
    }
}

impl Drop for CleanupGuard {
    fn drop(&mut self) {
        if !self.armed {
            return;
        }
        if self.path.is_dir() {
            let _ = fs::remove_dir_all(&self.path);
        } else {
            let _ = fs::remove_file(&self.path);
        }
    }
}

struct Copier<'a> {
    done: u64,
    total: u64,
    progress: Progress<'a>,
    buffer: Vec<u8>,
}

impl Copier<'_> {
    fn stream<R: Read, W: Write>(&mut self, input: &mut R, output: &mut W) -> io::Result<()> {
        loop {
            let read = input.read(&mut self.buffer)?;
            if read == 0 {
                return Ok(());
            }
            output.write_all(&self.buffer[..read])?;
            self.done += read as u64;
            (self.progress)(self.done, self.total);
        }
    }
}

fn failed(context: &str, err: impl std::fmt::Display) -> ForgetagError {
    ForgetagError::Internal(format!("{context}: {err}"))
}

fn invalid(message: &str) -> ForgetagError {
    ForgetagError::InvalidArgument(message.to_string())
}

pub fn home_dir() -> Result<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        if let Some(profile) = env_path("USERPROFILE") {
            return Ok(profile);
        }

        if let (Some(mut drive), Some(path)) =
            (std::env::var_os("HOMEDRIVE"), std::env::var_os("HOMEPATH"))
        {
            drive.push(path);
            return Ok(PathBuf::from(drive));
        }

        if let Some(home) = env_path("HOME") {
            return Ok(home);
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        if let Some(home) = env_path("HOME").or_else(|| env_path("USERPROFILE")) {
            return Ok(home);
        }
    }

    Err(ForgetagError::NotFound(
        "Home directory not found".to_string(),
    ))
}

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|value| !value.to_string_lossy().trim().is_empty())
        .map(PathBuf::from)
}

impl Library {
    pub fn new(home: &Path) -> Result<Self> {
        let library = Self {
            primary: home.join("forgetag-library"),
            legacy: home.join("Forge").join("Tag Library"),
        };
        fs::create_dir_all(&library.primary)
            .map_err(|err| failed("Failed to create library folder", err))?;
        library.remove_stale_staging();
        Ok(library)
    }

    fn roots(&self) -> Vec<&Path> {
        let mut roots = vec![self.primary.as_path()];
        if self.legacy.is_dir() && self.legacy != self.primary {
            roots.push(self.legacy.as_path());
        }
        roots
    }

    fn remove_stale_staging(&self) {
        let Ok(entries) = fs::read_dir(&self.primary) else {
            return;
        };
        for entry in entries.flatten() {
            if entry
                .file_name()
                .to_string_lossy()
                .starts_with(STAGING_PREFIX)
            {
                let _ = fs::remove_dir_all(entry.path());
            }
        }
    }

    fn new_staging_dir(&self) -> Result<CleanupGuard> {
        let path = self
            .primary
            .join(format!("{STAGING_PREFIX}{}", Uuid::now_v7()));
        fs::create_dir_all(&self.primary)
            .and_then(|_| fs::create_dir(&path))
            .map_err(|err| failed("Failed to prepare library folder", err))?;
        Ok(CleanupGuard::new(path))
    }

    /// Reads every item folder. One unreadable item is reported instead of
    /// hiding the rest of the library. Duplicate IDs and stale paths are repaired.
    pub fn scan(&self) -> Result<ScanReport> {
        let mut report = ScanReport::default();
        let mut seen = HashSet::new();

        for root in self.roots() {
            let mut directories = fs::read_dir(root)
                .map_err(|err| failed("Failed to read library", err))?
                .filter_map(|entry| entry.ok().map(|entry| entry.path()))
                .filter(|path| path.is_dir() && !is_hidden(path))
                .collect::<Vec<_>>();
            directories.sort();

            for directory in directories {
                let metadata_path = directory.join(METADATA_FILE);
                if !metadata_path.is_file() {
                    continue;
                }

                let name = directory
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                let mut metadata = match read_metadata(&metadata_path) {
                    Ok(metadata) => metadata,
                    Err(_) => {
                        report.issues.push(name);
                        continue;
                    }
                };
                let mut dirty = false;

                if metadata.created_at == 0 {
                    metadata.created_at = created_at_for(&metadata.id, &directory);
                }

                if metadata.id.trim().is_empty() || !seen.insert(metadata.id.clone()) {
                    metadata.id = new_id();
                    seen.insert(metadata.id.clone());
                    dirty = true;
                }

                if !is_valid_managed_path(&directory, &metadata.managed_path) {
                    metadata.managed_path =
                        resolve_managed_path(&directory, &metadata.managed_path)
                            .to_string_lossy()
                            .to_string();
                    dirty = true;
                }

                if dirty && write_metadata(&metadata_path, &metadata).is_err() {
                    report.issues.push(name);
                    continue;
                }

                report.items.push(ScannedItem {
                    content_stamp: content_stamp(Path::new(&metadata.managed_path)),
                    metadata,
                    item_dir: directory,
                });
            }
        }

        Ok(report)
    }

    /// Copies a source into a staging folder and publishes it in one rename,
    /// so a failed import never leaves a partial item.
    pub fn import_item(
        &self,
        request: ImportRequest,
        progress: Progress<'_>,
    ) -> Result<ItemMetadata> {
        let source = PathBuf::from(&request.source);
        if !source.exists() {
            return Err(ForgetagError::NotFound(format!(
                "Source not found: {}",
                request.source
            )));
        }
        self.ensure_importable(&source)?;

        let title = if request.title.trim().is_empty() {
            file_stem_or_name(&source)
        } else {
            request.title.trim().to_string()
        };
        let total = forgetag_indexer::extract::tree_size(&source)?;
        let mut copier = Copier {
            done: 0,
            total,
            progress,
            buffer: vec![0; COPY_BUFFER_BYTES],
        };
        let mut staging = self.new_staging_dir()?;
        let stored = copy_into_item_folder(&source, &staging.path, &mut copier)?;
        let final_dir = unique_path(&self.primary.join(sanitize_name(&title)));
        let managed_path = final_dir.join(stored.file_name().unwrap_or_default());
        let metadata = ItemMetadata {
            id: new_id(),
            kind: request.kind,
            source: request.source,
            title,
            date: request.date,
            tags: request.tags,
            description: request.description,
            managed_path: managed_path.to_string_lossy().to_string(),
            created_at: now_millis(),
        };

        write_metadata(&staging.path.join(METADATA_FILE), &metadata)?;
        fs::rename(&staging.path, &final_dir)
            .map_err(|err| failed("Failed to finish import", err))?;
        staging.disarm();
        Ok(metadata)
    }

    fn ensure_importable(&self, source: &Path) -> Result<()> {
        let source = source
            .canonicalize()
            .map_err(|err| failed("Failed to read source", err))?;

        for root in self.roots() {
            if let Ok(root) = root.canonicalize() {
                if root.starts_with(&source) {
                    return Err(invalid(
                        "This folder contains the forgetag library. Choose a folder inside it.",
                    ));
                }
            }
        }

        if let Ok(primary) = self.primary.canonicalize() {
            if source.starts_with(primary) {
                return Err(invalid("This is already in the forgetag library."));
            }
        }

        Ok(())
    }

    pub fn update_item(&self, item_dir: &Path, update: ItemUpdate) -> Result<()> {
        self.ensure_item_dir(item_dir)?;
        let metadata_path = item_dir.join(METADATA_FILE);
        let mut metadata = read_metadata(&metadata_path)?;
        let title = update.title.trim();
        if title.is_empty() {
            return Err(invalid("Title cannot be empty."));
        }
        metadata.title = title.to_string();
        metadata.date = update.date.trim().to_string();
        metadata.tags = update.tags;
        metadata.description = update.description;
        if metadata.created_at == 0 {
            metadata.created_at = created_at_for(&metadata.id, item_dir);
        }
        write_metadata(&metadata_path, &metadata)
    }

    /// Moves an item folder to the system trash so it can be restored there.
    pub fn trash_item(&self, item_dir: &Path) -> Result<()> {
        self.ensure_item_dir(item_dir)?;
        trash::delete(item_dir).map_err(|err| failed("Failed to move item to trash", err))
    }

    fn ensure_item_dir(&self, item_dir: &Path) -> Result<()> {
        let parent = item_dir.parent().unwrap_or(Path::new(""));
        if self.roots().contains(&parent) && item_dir.join(METADATA_FILE).is_file() {
            Ok(())
        } else {
            Err(ForgetagError::PermissionDenied(
                "Item is outside the forgetag library.".to_string(),
            ))
        }
    }

    /// Writes a complete backup beside the destination, then replaces it, so a
    /// failed export cannot damage an earlier backup at the same path.
    pub fn export(&self, destination: &Path, progress: Progress<'_>) -> Result<LibraryTransfer> {
        let destination = ensure_zip_extension(destination.to_path_buf());

        for root in self.roots() {
            if is_inside_directory(&destination, root) {
                return Err(invalid(
                    "Choose an export location outside the forgetag library.",
                ));
            }
        }

        let parent = destination
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        fs::create_dir_all(parent).map_err(|err| failed("Failed to create export folder", err))?;

        let mut entries = Vec::new();
        let mut used = HashSet::new();
        let mut item_count = 0;
        let mut total = 0;

        for root in self.roots() {
            let mut children = fs::read_dir(root)
                .map_err(|err| failed("Failed to read library", err))?
                .filter_map(|entry| entry.ok().map(|entry| entry.path()))
                .filter(|path| !is_hidden(path))
                .collect::<Vec<_>>();
            children.sort();

            for path in children {
                let name = path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                let unique = unique_name(&name, &used);
                used.insert(unique.clone());
                if path.is_dir() && path.join(METADATA_FILE).is_file() {
                    item_count += 1;
                }
                total += forgetag_indexer::extract::tree_size(&path).unwrap_or(0);
                entries.push((path, unique));
            }
        }

        let temporary = parent.join(format!(".forgetag-export-{}.part", Uuid::now_v7()));
        let mut guard = CleanupGuard::new(temporary.clone());
        let file = File::create(&temporary)
            .map_err(|err| failed("Failed to create export archive", err))?;
        let mut zip = ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        let mut copier = Copier {
            done: 0,
            total,
            progress,
            buffer: vec![0; COPY_BUFFER_BYTES],
        };

        for (path, name) in entries {
            add_path_to_zip(&mut zip, &path, &name, options, &mut copier)?;
        }

        zip.finish()
            .map_err(|err| failed("Failed to finish export archive", err))?;
        fs::rename(&temporary, &destination)
            .map_err(|err| failed("Failed to finish export archive", err))?;
        guard.disarm();

        Ok(LibraryTransfer {
            path: destination.to_string_lossy().to_string(),
            item_count,
            skipped_count: 0,
        })
    }

    /// Restores a backup through a staging folder. Nothing appears in the
    /// library unless the whole archive could be extracted.
    pub fn restore(&self, source: &Path, progress: Progress<'_>) -> Result<LibraryTransfer> {
        if !source.is_file() {
            return Err(ForgetagError::NotFound(
                "Import archive not found.".to_string(),
            ));
        }

        let file =
            File::open(source).map_err(|err| failed("Failed to open import archive", err))?;
        let mut archive =
            ZipArchive::new(file).map_err(|err| failed("Failed to read import archive", err))?;
        let staging = self.new_staging_dir()?;
        let mut mapped = HashMap::new();
        let mut total = 0;
        for index in 0..archive.len() {
            total += archive
                .by_index_raw(index)
                .map_err(|err| failed("Failed to read archive entry", err))?
                .size();
        }
        let mut copier = Copier {
            done: 0,
            total,
            progress,
            buffer: vec![0; COPY_BUFFER_BYTES],
        };

        for index in 0..archive.len() {
            let mut entry = archive
                .by_index(index)
                .map_err(|err| failed("Failed to read archive entry", err))?;
            if entry.is_symlink() {
                continue;
            }
            let Some(relative) = entry.enclosed_name() else {
                continue;
            };
            if relative.as_os_str().is_empty() {
                continue;
            }

            if entry.is_dir() {
                map_directory(&staging.path, &mut mapped, &relative)?;
                continue;
            }

            let parent = match relative.parent().filter(|p| !p.as_os_str().is_empty()) {
                Some(parent) => map_directory(&staging.path, &mut mapped, parent)?,
                None => staging.path.clone(),
            };
            let file_name = relative
                .file_name()
                .ok_or_else(|| invalid("Archive entry contains an unsupported path."))?;
            let destination =
                unique_path(&parent.join(sanitize_name(&file_name.to_string_lossy())));
            let mut output = File::create(&destination)
                .map_err(|err| failed("Failed to write imported file", err))?;
            copier
                .stream(&mut entry, &mut output)
                .map_err(|err| failed("Failed to copy imported file", err))?;
        }

        let mut item_count = 0;
        let mut skipped_count = 0;
        let children = fs::read_dir(&staging.path)
            .map_err(|err| failed("Failed to read imported items", err))?
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .collect::<Vec<_>>();

        for child in children {
            let name = child.file_name().unwrap_or_default().to_os_string();
            let target = unique_path(&self.primary.join(name));
            let metadata_path = child.join(METADATA_FILE);

            if child.is_dir() && metadata_path.is_file() {
                match read_metadata(&metadata_path) {
                    Ok(mut metadata) => {
                        let stored = resolve_managed_path(&child, &metadata.managed_path);
                        let relative = stored.strip_prefix(&child).unwrap_or(Path::new(""));
                        if metadata.created_at == 0 {
                            metadata.created_at = created_at_for(&metadata.id, &child);
                        }
                        metadata.id = new_id();
                        metadata.managed_path = target.join(relative).to_string_lossy().to_string();
                        write_metadata(&metadata_path, &metadata)?;
                        item_count += 1;
                    }
                    Err(_) => skipped_count += 1,
                }
            }

            fs::rename(&child, &target).map_err(|err| failed("Failed to finish import", err))?;
        }

        Ok(LibraryTransfer {
            path: source.to_string_lossy().to_string(),
            item_count,
            skipped_count,
        })
    }
}

fn map_directory(
    staging: &Path,
    mapped: &mut HashMap<PathBuf, PathBuf>,
    relative: &Path,
) -> Result<PathBuf> {
    let mut original = PathBuf::new();
    let mut current = staging.to_path_buf();

    for component in relative.components() {
        let Component::Normal(part) = component else {
            return Err(invalid("Archive entry contains an unsupported path."));
        };
        original.push(part);

        current = match mapped.get(&original) {
            Some(existing) => existing.clone(),
            None => {
                let created = unique_path(&current.join(sanitize_name(&part.to_string_lossy())));
                fs::create_dir_all(&created)
                    .map_err(|err| failed("Failed to create imported folder", err))?;
                mapped.insert(original.clone(), created.clone());
                created
            }
        };
    }

    Ok(current)
}

fn add_path_to_zip<W: Write + Seek>(
    zip: &mut ZipWriter<W>,
    path: &Path,
    name: &str,
    options: SimpleFileOptions,
    copier: &mut Copier<'_>,
) -> Result<()> {
    let file_type = fs::symlink_metadata(path)
        .map_err(|err| failed("Failed to read export file metadata", err))?
        .file_type();

    if file_type.is_symlink() {
        return match fs::metadata(path) {
            Ok(metadata) if metadata.is_file() => add_file_to_zip(zip, path, name, options, copier),
            _ => Ok(()),
        };
    }

    if file_type.is_dir() {
        zip.add_directory(format!("{name}/"), options)
            .map_err(|err| failed("Failed to add folder to export archive", err))?;

        let mut children = fs::read_dir(path)
            .map_err(|err| failed("Failed to read folder", err))?
            .filter_map(|entry| entry.ok())
            .collect::<Vec<_>>();
        children.sort_by_key(|entry| entry.file_name());

        for entry in children {
            let child = format!("{name}/{}", entry.file_name().to_string_lossy());
            add_path_to_zip(zip, &entry.path(), &child, options, copier)?;
        }

        return Ok(());
    }

    if file_type.is_file() {
        add_file_to_zip(zip, path, name, options, copier)
    } else {
        Ok(())
    }
}

fn add_file_to_zip<W: Write + Seek>(
    zip: &mut ZipWriter<W>,
    path: &Path,
    name: &str,
    options: SimpleFileOptions,
    copier: &mut Copier<'_>,
) -> Result<()> {
    let mut input = File::open(path).map_err(|err| failed("Failed to read file", err))?;
    let size = input
        .metadata()
        .map_err(|err| failed("Failed to read file", err))?
        .len();
    zip.start_file(name, options.large_file(size >= ZIP32_LIMIT))
        .map_err(|err| failed("Failed to add file to export archive", err))?;
    copier
        .stream(&mut input, zip)
        .map_err(|err| failed("Failed to write export archive", err))
}

fn read_metadata(path: &Path) -> Result<ItemMetadata> {
    let bytes = fs::read(path).map_err(|err| failed("Failed to read metadata", err))?;
    serde_json::from_slice(&bytes).map_err(|err| failed("Failed to parse metadata", err))
}

fn write_metadata(path: &Path, metadata: &ItemMetadata) -> Result<()> {
    let bytes = serde_json::to_vec_pretty(metadata)
        .map_err(|err| failed("Failed to serialize metadata", err))?;
    let temporary = path.with_file_name(format!(".metadata-{}.tmp", Uuid::now_v7()));
    let mut guard = CleanupGuard::new(temporary.clone());
    let mut file =
        File::create(&temporary).map_err(|err| failed("Failed to write metadata", err))?;
    file.write_all(&bytes)
        .and_then(|_| file.sync_all())
        .map_err(|err| failed("Failed to write metadata", err))?;
    drop(file);
    fs::rename(&temporary, path).map_err(|err| failed("Failed to write metadata", err))?;
    guard.disarm();
    Ok(())
}

fn is_hidden(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|name| name.to_string_lossy().starts_with('.'))
}

fn is_valid_managed_path(item_dir: &Path, managed_path: &str) -> bool {
    let path = Path::new(managed_path);
    path.exists()
        && path.starts_with(item_dir)
        && !path
            .components()
            .any(|component| matches!(component, Component::ParentDir))
}

/// Finds the stored content, preferring the name recorded in the metadata.
/// Handles paths written on another machine or operating system.
fn resolve_managed_path(item_dir: &Path, previous: &str) -> PathBuf {
    let recorded = previous
        .rsplit(['/', '\\'])
        .find(|part| !part.is_empty())
        .map(sanitize_name);

    if let Some(name) = recorded.filter(|name| name != METADATA_FILE) {
        let candidate = item_dir.join(name);
        if candidate.exists() {
            return candidate;
        }
    }

    let mut children = fs::read_dir(item_dir)
        .map(|entries| {
            entries
                .filter_map(|entry| entry.ok().map(|entry| entry.path()))
                .filter(|path| {
                    path.file_name().is_some_and(|name| name != METADATA_FILE) && !is_hidden(path)
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    children.sort();
    children
        .into_iter()
        .next()
        .unwrap_or_else(|| item_dir.to_path_buf())
}

fn content_stamp(path: &Path) -> String {
    let Ok(metadata) = fs::metadata(path) else {
        return "missing".to_string();
    };
    let modified = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_millis())
        .unwrap_or_default();
    format!("{}:{modified}", metadata.len())
}

fn created_at_for(id: &str, item_dir: &Path) -> i64 {
    id.strip_prefix("item-")
        .and_then(|value| value.parse::<i64>().ok())
        .or_else(|| {
            fs::metadata(item_dir)
                .and_then(|metadata| metadata.modified())
                .ok()
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map(|duration| duration.as_millis() as i64)
        })
        .unwrap_or_default()
}

fn new_id() -> String {
    format!("item-{}", Uuid::now_v7())
}

fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or_default()
}

fn ensure_zip_extension(mut path: PathBuf) -> PathBuf {
    if path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("zip"))
    {
        return path;
    }

    path.as_mut_os_string().push(".zip");
    path
}

pub fn is_archive_path(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| {
            matches!(
                extension.to_ascii_lowercase().as_str(),
                "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" | "tgz"
            )
        })
        .unwrap_or(false)
}

fn copy_into_item_folder(
    source: &Path,
    item_dir: &Path,
    copier: &mut Copier<'_>,
) -> Result<PathBuf> {
    let name = source
        .file_name()
        .and_then(|name| name.to_str())
        .map(sanitize_name)
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "imported-item".to_string());
    let name = if name.eq_ignore_ascii_case(METADATA_FILE) {
        RESERVED_SOURCE_NAME.to_string()
    } else {
        name
    };
    let destination = unique_path(&item_dir.join(name));
    let metadata =
        fs::metadata(source).map_err(|err| failed("Failed to read source metadata", err))?;

    if metadata.is_dir() {
        copy_dir(source, &destination, copier)?;
    } else if metadata.is_file() {
        copy_file(source, &destination, copier)?;
    } else {
        return Err(invalid("Source type is not supported."));
    }

    Ok(destination)
}

fn copy_dir(source: &Path, destination: &Path, copier: &mut Copier<'_>) -> Result<()> {
    fs::create_dir_all(destination).map_err(|err| failed("Failed to create folder", err))?;

    for entry in fs::read_dir(source).map_err(|err| failed("Failed to read folder", err))? {
        let entry = entry.map_err(|err| failed("Failed to read folder entry", err))?;
        let entry_path = entry.path();
        let file_type = entry
            .file_type()
            .map_err(|err| failed("Failed to read folder entry type", err))?;
        let destination_path = unique_path(
            &destination.join(sanitize_name(entry.file_name().to_string_lossy().as_ref())),
        );

        if file_type.is_dir() {
            copy_dir(&entry_path, &destination_path, copier)?;
        } else if file_type.is_file()
            || (file_type.is_symlink()
                && fs::metadata(&entry_path).is_ok_and(|target| target.is_file()))
        {
            copy_file(&entry_path, &destination_path, copier)?;
        }
    }

    Ok(())
}

fn copy_file(source: &Path, destination: &Path, copier: &mut Copier<'_>) -> Result<()> {
    let mut input = File::open(source).map_err(|err| failed("Failed to read file", err))?;
    let permissions = input
        .metadata()
        .map_err(|err| failed("Failed to read file", err))?
        .permissions();
    let mut output = File::create(destination).map_err(|err| failed("Failed to copy file", err))?;
    copier
        .stream(&mut input, &mut output)
        .map_err(|err| failed("Failed to copy file", err))?;
    drop(output);
    fs::set_permissions(destination, permissions).map_err(|err| failed("Failed to copy file", err))
}

fn unique_name(name: &str, used: &HashSet<String>) -> String {
    if !used.contains(name) {
        return name.to_string();
    }

    (1..)
        .map(|index| format!("{name}-{index}"))
        .find(|candidate| !used.contains(candidate))
        .unwrap_or_else(|| name.to_string())
}

fn unique_path(path: &Path) -> PathBuf {
    if !path.exists() {
        return path.to_path_buf();
    }

    let parent = path.parent().unwrap_or_else(|| Path::new(""));
    let stem = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("item");
    let extension = path.extension().and_then(|extension| extension.to_str());

    for index in 1.. {
        let file_name = match extension {
            Some(extension) => format!("{stem}-{index}.{extension}"),
            None => format!("{stem}-{index}"),
        };
        let candidate = parent.join(file_name);
        if !candidate.exists() {
            return candidate;
        }
    }

    path.to_path_buf()
}

fn sanitize_name(value: &str) -> String {
    let mut name = value
        .chars()
        .map(|character| match character {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '-',
            character if character.is_control() => '-',
            character => character,
        })
        .collect::<String>()
        .trim()
        .trim_matches('.')
        .to_string();

    if name.is_empty() {
        name = "item".to_string();
    }

    name = limit_name_length(&name);

    if is_windows_reserved_name(&name) {
        name = format!("_{name}");
    }

    name
}

fn truncate_bytes(value: &str, limit: usize) -> &str {
    let mut end = limit.min(value.len());
    while !value.is_char_boundary(end) {
        end -= 1;
    }
    &value[..end]
}

/// Filesystems limit names in bytes, and Turkish letters take two bytes each.
fn limit_name_length(value: &str) -> String {
    if value.len() <= MAX_SAFE_NAME_BYTES {
        return value.to_string();
    }

    let path = Path::new(value);
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .filter(|extension| extension.len() < 24)
        .map(|extension| format!(".{extension}"))
        .unwrap_or_default();
    let stem = value.strip_suffix(extension.as_str()).unwrap_or(value);
    let trimmed =
        truncate_bytes(stem, MAX_SAFE_NAME_BYTES - extension.len()).trim_end_matches([' ', '.']);

    format!("{trimmed}{extension}")
}

fn is_windows_reserved_name(value: &str) -> bool {
    let stem = value
        .split('.')
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase();

    matches!(
        stem.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

fn is_inside_directory(path: &Path, directory: &Path) -> bool {
    let normalized_directory = directory
        .canonicalize()
        .unwrap_or_else(|_| directory.to_path_buf());
    let normalized_parent = path
        .parent()
        .and_then(|parent| parent.canonicalize().ok())
        .unwrap_or_else(|| path.parent().unwrap_or_else(|| Path::new("")).to_path_buf());

    normalized_parent.starts_with(normalized_directory)
}

fn file_stem_or_name(path: &Path) -> String {
    path.file_stem()
        .or_else(|| path.file_name())
        .and_then(|name| name.to_str())
        .unwrap_or("item")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn no_progress(_: u64, _: u64) {}

    fn setup() -> (tempfile::TempDir, Library) {
        let home = tempfile::tempdir().unwrap();
        let library = Library::new(home.path()).unwrap();
        (home, library)
    }

    fn request(kind: &str, source: &Path, title: &str) -> ImportRequest {
        ImportRequest {
            kind: kind.to_string(),
            source: source.to_string_lossy().to_string(),
            title: title.to_string(),
            date: "2026-11-21".to_string(),
            tags: String::new(),
            description: String::new(),
        }
    }

    fn add_file(library: &Library, home: &Path, name: &str, title: &str) -> ItemMetadata {
        let source = home.join(name);
        fs::write(&source, name).unwrap();
        library
            .import_item(request("file", &source, title), &no_progress)
            .unwrap()
    }

    fn library_entries(home: &Path) -> Vec<String> {
        let mut names = fs::read_dir(home.join("forgetag-library"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().to_string())
            .collect::<Vec<_>>();
        names.sort();
        names
    }

    #[test]
    fn source_named_metadata_json_survives() {
        let (home, library) = setup();
        let source = home.path().join("metadata.json");
        fs::write(&source, "USER DATA").unwrap();
        let item = library
            .import_item(request("file", &source, "config"), &no_progress)
            .unwrap();
        assert_eq!(fs::read_to_string(&item.managed_path).unwrap(), "USER DATA");
        assert_eq!(library.scan().unwrap().items.len(), 1);
    }

    #[test]
    fn one_corrupt_metadata_does_not_hide_library() {
        let (home, library) = setup();
        add_file(&library, home.path(), "good.txt", "good");
        let bad = home.path().join("forgetag-library/bad");
        fs::create_dir_all(&bad).unwrap();
        fs::write(bad.join(METADATA_FILE), "{not json").unwrap();

        let report = library.scan().unwrap();
        assert_eq!(report.items.len(), 1);
        assert_eq!(report.issues, vec!["bad"]);
    }

    #[test]
    fn restore_assigns_unique_ids() {
        let (home, library) = setup();
        for index in 0..50 {
            add_file(
                &library,
                home.path(),
                &format!("f{index}.txt"),
                &format!("t{index}"),
            );
        }
        let zip = home.path().join("backup.zip");
        library.export(&zip, &no_progress).unwrap();
        fs::remove_dir_all(home.path().join("forgetag-library")).unwrap();
        let result = library.restore(&zip, &no_progress).unwrap();
        assert_eq!(result.item_count, 50);

        let items = library.scan().unwrap().items;
        let unique = items
            .iter()
            .map(|item| item.metadata.id.clone())
            .collect::<HashSet<_>>();
        assert_eq!(unique.len(), 50);
        for item in items {
            assert!(Path::new(&item.metadata.managed_path).is_file());
        }
    }

    #[test]
    fn scan_repairs_duplicate_ids_from_old_restores() {
        let (home, library) = setup();
        let first = add_file(&library, home.path(), "a.txt", "a");
        let second = add_file(&library, home.path(), "b.txt", "b");
        let path = home.path().join("forgetag-library/b").join(METADATA_FILE);
        let mut metadata = read_metadata(&path).unwrap();
        assert_eq!(metadata.id, second.id);
        metadata.id = first.id.clone();
        write_metadata(&path, &metadata).unwrap();

        let ids = library
            .scan()
            .unwrap()
            .items
            .into_iter()
            .map(|item| item.metadata.id)
            .collect::<HashSet<_>>();
        assert_eq!(ids.len(), 2);

        let stable = library
            .scan()
            .unwrap()
            .items
            .into_iter()
            .map(|item| item.metadata.id)
            .collect::<HashSet<_>>();
        assert_eq!(ids, stable);
    }

    #[test]
    fn export_includes_legacy_items_without_name_clash() {
        let (home, library) = setup();
        add_file(&library, home.path(), "new.txt", "same");
        let old = home.path().join("Forge/Tag Library/same");
        fs::create_dir_all(&old).unwrap();
        fs::write(old.join("a.txt"), "legacy").unwrap();
        write_metadata(
            &old.join(METADATA_FILE),
            &ItemMetadata {
                id: "item-1".into(),
                kind: "file".into(),
                source: "a.txt".into(),
                title: "same".into(),
                date: "2020-01-01".into(),
                tags: String::new(),
                description: String::new(),
                managed_path: old.join("a.txt").to_string_lossy().to_string(),
                created_at: 0,
            },
        )
        .unwrap();
        assert_eq!(library.scan().unwrap().items.len(), 2);

        let zip = home.path().join("backup.zip");
        assert_eq!(library.export(&zip, &no_progress).unwrap().item_count, 2);

        let target = tempfile::tempdir().unwrap();
        let restored = Library::new(target.path()).unwrap();
        assert_eq!(restored.restore(&zip, &no_progress).unwrap().item_count, 2);
        assert_eq!(restored.scan().unwrap().items.len(), 2);
    }

    #[test]
    fn long_turkish_title_imports() {
        let (home, library) = setup();
        let source = home.path().join("a.txt");
        fs::write(&source, "x").unwrap();
        library
            .import_item(request("file", &source, &"ş".repeat(179)), &no_progress)
            .unwrap();
    }

    #[test]
    fn restore_keeps_names_that_sanitize_equal() {
        let (home, library) = setup();
        let zip_path = home.path().join("in.zip");
        let mut zip = ZipWriter::new(File::create(&zip_path).unwrap());
        let options = SimpleFileOptions::default();
        zip.start_file("item/a:b.txt", options).unwrap();
        zip.write_all(b"first").unwrap();
        zip.start_file("item/a?b.txt", options).unwrap();
        zip.write_all(b"second").unwrap();
        zip.finish().unwrap();

        library.restore(&zip_path, &no_progress).unwrap();
        let count = fs::read_dir(home.path().join("forgetag-library/item"))
            .unwrap()
            .count();
        assert_eq!(count, 2);
    }

    #[test]
    fn restore_rejects_path_traversal() {
        let (home, library) = setup();
        let zip_path = home.path().join("evil.zip");
        let mut zip = ZipWriter::new(File::create(&zip_path).unwrap());
        zip.start_file("../../escaped.txt", SimpleFileOptions::default())
            .unwrap();
        zip.write_all(b"x").unwrap();
        zip.finish().unwrap();

        library.restore(&zip_path, &no_progress).unwrap();
        assert!(!home.path().join("escaped.txt").exists());
        assert!(!home.path().parent().unwrap().join("escaped.txt").exists());
    }

    #[test]
    fn failed_restore_leaves_library_untouched() {
        let (home, library) = setup();
        add_file(&library, home.path(), "keep.txt", "keep");
        let before = library_entries(home.path());
        let bad = home.path().join("bad.zip");
        fs::write(&bad, "not a zip").unwrap();
        assert!(library.restore(&bad, &no_progress).is_err());
        assert_eq!(library_entries(home.path()), before);
    }

    #[test]
    fn restore_skips_corrupt_item_but_keeps_valid_ones() {
        let (home, library) = setup();
        let zip_path = home.path().join("mixed.zip");
        let mut zip = ZipWriter::new(File::create(&zip_path).unwrap());
        let options = SimpleFileOptions::default();
        zip.start_file("bad/metadata.json", options).unwrap();
        zip.write_all(b"{broken").unwrap();
        zip.start_file("good/a.txt", options).unwrap();
        zip.write_all(b"a").unwrap();
        zip.start_file("good/metadata.json", options).unwrap();
        zip.write_all(
            br#"{"id":"item-1","kind":"file","source":"a.txt","title":"good","date":"","tags":"","description":"","managedPath":"C:\\old\\good\\a.txt"}"#,
        )
        .unwrap();
        zip.finish().unwrap();

        let result = library.restore(&zip_path, &no_progress).unwrap();
        assert_eq!((result.item_count, result.skipped_count), (1, 1));
        let report = library.scan().unwrap();
        assert_eq!(report.items.len(), 1);
        assert!(report.items[0].metadata.managed_path.ends_with("a.txt"));
    }

    #[test]
    fn importing_parent_of_library_is_rejected() {
        let (home, library) = setup();
        fs::write(home.path().join("note.txt"), "x").unwrap();
        let before = library_entries(home.path());
        assert!(library
            .import_item(request("folder", home.path(), "home"), &no_progress)
            .is_err());
        assert_eq!(library_entries(home.path()), before);
    }

    #[test]
    fn importing_from_inside_library_is_rejected() {
        let (home, library) = setup();
        let item = add_file(&library, home.path(), "a.txt", "a");
        assert!(library
            .import_item(
                request("file", Path::new(&item.managed_path), "copy"),
                &no_progress
            )
            .is_err());
    }

    #[test]
    fn failed_copy_leaves_no_partial_item() {
        let (home, library) = setup();
        let before = library_entries(home.path());
        assert!(library
            .import_item(
                request("file", &home.path().join("missing.txt"), "x"),
                &no_progress
            )
            .is_err());
        assert_eq!(library_entries(home.path()), before);
    }

    #[test]
    fn stale_staging_is_removed_and_never_listed() {
        let home = tempfile::tempdir().unwrap();
        let stale = home.path().join("forgetag-library/.staging-old");
        fs::create_dir_all(&stale).unwrap();
        fs::write(stale.join(METADATA_FILE), "{}").unwrap();
        let library = Library::new(home.path()).unwrap();
        assert!(!stale.exists());
        assert!(library.scan().unwrap().issues.is_empty());
    }

    #[test]
    fn failed_export_keeps_previous_backup() {
        let (home, library) = setup();
        add_file(&library, home.path(), "a.txt", "a");
        let parent = home.path().join("backups");
        fs::create_dir_all(&parent).unwrap();
        let zip = parent.join("backup.zip");
        fs::create_dir(&zip).unwrap();
        assert!(library.export(&zip, &no_progress).is_err());
        assert!(zip.is_dir());
        assert_eq!(fs::read_dir(&parent).unwrap().count(), 1);
    }

    #[test]
    fn update_keeps_files_and_id() {
        let (home, library) = setup();
        let item = add_file(&library, home.path(), "a.txt", "old");
        let directory = home.path().join("forgetag-library/old");
        library
            .update_item(
                &directory,
                ItemUpdate {
                    title: "yeni".into(),
                    date: "2026-01-01".into(),
                    tags: "iş".into(),
                    description: "not".into(),
                },
            )
            .unwrap();
        let stored = library.scan().unwrap().items.remove(0).metadata;
        assert_eq!((stored.id, stored.title.as_str()), (item.id, "yeni"));
        assert_eq!(fs::read_to_string(stored.managed_path).unwrap(), "a.txt");
    }

    #[test]
    fn item_operations_reject_paths_outside_library() {
        let (home, library) = setup();
        let outside = home.path().join("outside");
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join(METADATA_FILE), "{}").unwrap();
        assert!(library.trash_item(&outside).is_err());
        assert!(outside.exists());
    }

    #[test]
    fn metadata_from_older_versions_still_loads() {
        let (home, library) = setup();
        let directory = home.path().join("forgetag-library/old");
        fs::create_dir_all(&directory).unwrap();
        let managed = directory.join("a.txt");
        fs::write(&managed, "x").unwrap();
        let json = format!(
            r#"{{"id":"item-1700000000000","kind":"file","source":"a","title":"old","date":"","tags":"","description":"","managedPath":{}}}"#,
            serde_json::to_string(&managed).unwrap()
        );
        fs::write(directory.join(METADATA_FILE), json).unwrap();
        let item = library.scan().unwrap().items.remove(0);
        assert_eq!(item.metadata.created_at, 1_700_000_000_000);
    }

    #[cfg(target_os = "linux")]
    #[test]
    #[ignore = "run with XDG_DATA_HOME set to a directory under the system temp folder"]
    fn trash_moves_item_to_system_trash() {
        // Guard against touching the developer's real trash.
        let data_home = PathBuf::from(std::env::var_os("XDG_DATA_HOME").unwrap());
        assert!(data_home.starts_with(std::env::temp_dir()));
        fs::create_dir_all(&data_home).unwrap();
        let home = tempfile::tempdir_in(&data_home).unwrap();
        let library = Library::new(home.path()).unwrap();
        add_file(&library, home.path(), "a.txt", "a");
        let directory = home.path().join("forgetag-library/a");

        library.trash_item(&directory).unwrap();

        assert!(!directory.exists());
        assert!(library.scan().unwrap().items.is_empty());
        assert!(data_home.join("Trash/files/a/a.txt").is_file());
    }

    #[test]
    #[ignore = "writes a sparse file larger than 4 GiB"]
    fn export_handles_file_over_4gb() {
        let (home, library) = setup();
        let item = add_file(&library, home.path(), "seed.txt", "large");
        let big = File::create(&item.managed_path).unwrap();
        big.set_len(4 * 1024 * 1024 * 1024 + 1).unwrap();
        drop(big);
        library
            .export(&home.path().join("large.zip"), &no_progress)
            .unwrap();
    }
}
