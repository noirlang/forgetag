//! Content extraction, hashing, previews, and optional OCR.
//!
//! OCR and PDF support use the system `tesseract` and Poppler tools when they
//! are installed. Nothing leaves the machine, and the app works without them.

use flate2::read::GzDecoder;
use forgetag_core::{ForgetagError, Result};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    ffi::{OsStr, OsString},
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};
use zip::ZipArchive;

const MAX_TEXT_FILE_BYTES: u64 = 1024 * 1024;
const MAX_TEXT_TOTAL_BYTES: usize = 8 * 1024 * 1024;
const MAX_INDEXED_FILES: usize = 5_000;
const MAX_OCR_IMAGES: usize = 100;
const MAX_OCR_IMAGE_BYTES: u64 = 40 * 1024 * 1024;
const MAX_OCR_PDF_PAGES: u32 = 20;
const MAX_PDF_PAGES: u32 = 500;
const MIN_PDF_TEXT_CHARS: usize = 24;
const MAX_TOOL_OUTPUT: u64 = 64 * 1024 * 1024;
const MAX_ARCHIVE_NAMES: usize = 5_000;
const OCR_TIMEOUT: Duration = Duration::from_secs(180);
const PDF_TIMEOUT: Duration = Duration::from_secs(60);
const PROBE_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FileClass {
    Image,
    Text,
    Pdf,
    Archive,
    Other,
}

#[derive(Debug, Clone, Default)]
pub struct OcrConfig {
    pub tesseract: Option<PathBuf>,
    pub languages: Vec<String>,
}

impl OcrConfig {
    pub fn language_key(&self) -> String {
        if self.tesseract.is_some() {
            self.languages.join("+")
        } else {
            String::new()
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OcrAvailability {
    pub available: bool,
    pub version: Option<String>,
    pub languages: Vec<String>,
    pub pdf_tools: bool,
}

#[derive(Debug, Default)]
pub struct Extraction {
    pub size: Option<u64>,
    pub hash: Option<String>,
    pub text: String,
    pub ocr: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListingEntry {
    pub name: String,
    pub size: u64,
    pub is_dir: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Listing {
    pub entries: Vec<ListingEntry>,
    pub total: usize,
    pub supported: bool,
}

fn io_err(context: &str, err: io::Error) -> ForgetagError {
    ForgetagError::Internal(format!("{context}: {err}"))
}

fn lower_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

pub fn classify(path: &Path) -> FileClass {
    let name = lower_name(path);
    let extension = name.rsplit('.').next().unwrap_or_default();

    match extension {
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "tif" | "tiff" => FileClass::Image,
        "pdf" => FileClass::Pdf,
        "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" | "tgz" => FileClass::Archive,
        _ if looks_like_text(path) => FileClass::Text,
        _ => FileClass::Other,
    }
}

fn looks_like_text(path: &Path) -> bool {
    let Ok(file) = File::open(path) else {
        return false;
    };
    let mut sample = Vec::with_capacity(8192);
    if file.take(8192).read_to_end(&mut sample).is_err() || sample.is_empty() {
        return false;
    }
    if sample.contains(&0) {
        return false;
    }

    match std::str::from_utf8(&sample) {
        Ok(_) => true,
        // The sample may end inside a multi-byte character.
        Err(err) => err.error_len().is_none(),
    }
}

/// Files under `root` in stable order. Symlinked files are followed, symlinked
/// directories are not, matching how items are copied into the library.
fn walk_files(root: &Path) -> io::Result<Vec<PathBuf>> {
    let metadata = fs::symlink_metadata(root)?;
    if !metadata.is_dir() {
        return Ok(vec![root.to_path_buf()]);
    }

    let mut files = Vec::new();
    let mut pending = vec![root.to_path_buf()];

    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(&directory)? {
            let path = entry?.path();
            let metadata = fs::symlink_metadata(&path)?;
            if metadata.is_dir() {
                pending.push(path);
            } else if metadata.is_file()
                || (metadata.file_type().is_symlink()
                    && fs::metadata(&path).is_ok_and(|target| target.is_file()))
            {
                files.push(path);
            }
        }
    }

    files.sort();
    Ok(files)
}

/// Total size of a file or folder, counted the way items are copied.
pub fn tree_size(path: &Path) -> Result<u64> {
    let files = walk_files(path).map_err(|err| io_err("Failed to read source", err))?;
    let mut total = 0;
    for file in files {
        total += fs::metadata(&file)
            .map_err(|err| io_err("Failed to read source", err))?
            .len();
    }
    Ok(total)
}

/// SHA-256 of a file's bytes, or of a folder's relative paths and file bytes.
pub fn hash_path(path: &Path) -> Result<(String, u64)> {
    let files = walk_files(path).map_err(|err| io_err("Failed to read content", err))?;
    let is_dir = fs::metadata(path)
        .map_err(|err| io_err("Failed to read content", err))?
        .is_dir();
    let mut hasher = Sha256::new();
    let mut size = 0;

    for file in files {
        if is_dir {
            let relative = file.strip_prefix(path).unwrap_or(&file);
            let parts = relative
                .components()
                .map(|part| part.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            hasher.update(b"file\0");
            hasher.update(parts.as_bytes());
            hasher.update(b"\0");
        }

        let mut input = File::open(&file).map_err(|err| io_err("Failed to read content", err))?;
        size += io::copy(&mut input, &mut hasher)
            .map_err(|err| io_err("Failed to hash content", err))?;
    }

    let digest = hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    Ok((digest, size))
}

/// Extracts searchable content. Problems with one file are reported without
/// discarding what could be read from the others.
pub fn extract(path: &Path, ocr: &OcrConfig) -> Extraction {
    let mut result = Extraction::default();

    match hash_path(path) {
        Ok((hash, size)) => {
            result.hash = Some(hash);
            result.size = Some(size);
        }
        Err(err) => {
            result.error = Some(err.to_string());
            return result;
        }
    }

    let files = match walk_files(path) {
        Ok(files) => files,
        Err(err) => {
            result.error = Some(format!("Failed to read content: {err}"));
            return result;
        }
    };
    let mut ocr_images = 0;

    for file in files.iter().take(MAX_INDEXED_FILES) {
        if result.text.len() + result.ocr.len() >= MAX_TEXT_TOTAL_BYTES {
            break;
        }

        let outcome = match classify(file) {
            FileClass::Text => read_text(file, MAX_TEXT_FILE_BYTES).map(|(text, _)| {
                push_text(&mut result.text, &text);
            }),
            FileClass::Pdf => extract_pdf(file, ocr, &mut result),
            FileClass::Image if ocr.tesseract.is_some() && ocr_images < MAX_OCR_IMAGES => {
                ocr_images += 1;
                ocr_image(file, ocr).map(|text| push_text(&mut result.ocr, &text))
            }
            FileClass::Archive => {
                if let Ok(listing) = list_archive(file, MAX_ARCHIVE_NAMES) {
                    for entry in listing.entries {
                        push_text(&mut result.text, &entry.name);
                    }
                }
                Ok(())
            }
            _ => Ok(()),
        };

        if let Err(message) = outcome {
            let name = file
                .file_name()
                .unwrap_or(file.as_os_str())
                .to_string_lossy();
            result.error.get_or_insert(format!("{name}: {message}"));
        }
    }

    result
}

fn push_text(target: &mut String, text: &str) {
    let text = text.trim();
    if text.is_empty() {
        return;
    }
    if !target.is_empty() {
        target.push('\n');
    }
    target.push_str(text);
}

/// Reads up to `limit` bytes of UTF-8, reporting whether the file was cut.
pub fn read_text(path: &Path, limit: u64) -> std::result::Result<(String, bool), String> {
    let file = File::open(path).map_err(|err| format!("Failed to read file: {err}"))?;
    let length = file
        .metadata()
        .map_err(|err| format!("Failed to read file: {err}"))?
        .len();
    let mut bytes = Vec::new();
    file.take(limit)
        .read_to_end(&mut bytes)
        .map_err(|err| format!("Failed to read file: {err}"))?;

    let text = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(err) => {
            let valid = err.utf8_error().valid_up_to();
            let bytes = err.into_bytes();
            if valid + 4 >= bytes.len() {
                String::from_utf8_lossy(&bytes[..valid]).into_owned()
            } else {
                String::from_utf8_lossy(&bytes).into_owned()
            }
        }
    };

    Ok((text, length > limit))
}

fn extract_pdf(
    path: &Path,
    ocr: &OcrConfig,
    result: &mut Extraction,
) -> std::result::Result<(), String> {
    let Some(pdftotext) = find_program("pdftotext") else {
        return Ok(());
    };
    let last_page = MAX_PDF_PAGES.to_string();
    let output = run_tool(
        &pdftotext,
        &[
            OsStr::new("-enc"),
            OsStr::new("UTF-8"),
            OsStr::new("-l"),
            OsStr::new(&last_page),
            path.as_os_str(),
            OsStr::new("-"),
        ],
        PDF_TIMEOUT,
    )?;
    let text = String::from_utf8_lossy(&output);
    let meaningful = text.chars().filter(|c| c.is_alphanumeric()).count();

    if meaningful >= MIN_PDF_TEXT_CHARS {
        push_text(&mut result.text, &text);
        return Ok(());
    }

    if ocr.tesseract.is_none() {
        return Ok(());
    }
    let Some(pdftoppm) = find_program("pdftoppm") else {
        return Ok(());
    };

    let pages = tempfile::tempdir().map_err(|err| format!("Failed to prepare OCR: {err}"))?;
    let root = pages.path().join("page");
    let last_page = MAX_OCR_PDF_PAGES.to_string();
    run_tool(
        &pdftoppm,
        &[
            OsStr::new("-r"),
            OsStr::new("200"),
            OsStr::new("-png"),
            OsStr::new("-l"),
            OsStr::new(&last_page),
            path.as_os_str(),
            root.as_os_str(),
        ],
        OCR_TIMEOUT,
    )?;

    for page in walk_files(pages.path()).map_err(|err| format!("Failed to read pages: {err}"))? {
        push_text(&mut result.ocr, &ocr_image(&page, ocr)?);
    }

    Ok(())
}

fn ocr_image(path: &Path, config: &OcrConfig) -> std::result::Result<String, String> {
    let Some(tesseract) = &config.tesseract else {
        return Ok(String::new());
    };
    let size = fs::metadata(path)
        .map_err(|err| format!("Failed to read image: {err}"))?
        .len();
    if size > MAX_OCR_IMAGE_BYTES {
        return Ok(String::new());
    }

    let mut args: Vec<OsString> = vec![path.as_os_str().to_owned(), "stdout".into()];
    if !config.languages.is_empty() {
        args.push("-l".into());
        args.push(config.languages.join("+").into());
    }
    let args = args.iter().map(OsString::as_os_str).collect::<Vec<_>>();
    let output = run_tool(tesseract, &args, OCR_TIMEOUT)?;
    Ok(String::from_utf8_lossy(&output).trim().to_string())
}

/// Renders the first PDF page as PNG bytes when Poppler is installed.
pub fn render_pdf_page(path: &Path) -> Option<Vec<u8>> {
    let pdftoppm = find_program("pdftoppm")?;
    run_tool(
        &pdftoppm,
        &[
            OsStr::new("-f"),
            OsStr::new("1"),
            OsStr::new("-l"),
            OsStr::new("1"),
            OsStr::new("-singlefile"),
            OsStr::new("-png"),
            OsStr::new("-r"),
            OsStr::new("110"),
            path.as_os_str(),
        ],
        PDF_TIMEOUT,
    )
    .ok()
    .filter(|bytes| !bytes.is_empty())
}

pub fn list_folder(path: &Path, limit: usize) -> Result<Listing> {
    let files = walk_files(path).map_err(|err| io_err("Failed to read folder", err))?;
    let total = files.len();
    let entries = files
        .iter()
        .take(limit)
        .map(|file| ListingEntry {
            name: file
                .strip_prefix(path)
                .unwrap_or(file)
                .to_string_lossy()
                .to_string(),
            size: fs::metadata(file).map(|meta| meta.len()).unwrap_or(0),
            is_dir: false,
        })
        .collect();

    Ok(Listing {
        entries,
        total,
        supported: true,
    })
}

/// Lists ZIP, TAR, and gzipped TAR archives without extracting them.
pub fn list_archive(path: &Path, limit: usize) -> Result<Listing> {
    let name = lower_name(path);
    let open = || File::open(path).map_err(|err| io_err("Failed to open archive", err));

    if name.ends_with(".zip") {
        let mut archive = ZipArchive::new(open()?)
            .map_err(|err| ForgetagError::Internal(format!("Failed to read archive: {err}")))?;
        let total = archive.len();
        let mut entries = Vec::new();
        for index in 0..total.min(limit) {
            let entry = archive
                .by_index_raw(index)
                .map_err(|err| ForgetagError::Internal(format!("Failed to read archive: {err}")))?;
            entries.push(ListingEntry {
                name: entry.name().to_string(),
                size: entry.size(),
                is_dir: entry.is_dir(),
            });
        }
        return Ok(Listing {
            entries,
            total,
            supported: true,
        });
    }

    if name.ends_with(".tar") {
        return list_tar(open()?, limit);
    }

    if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
        return list_tar(GzDecoder::new(open()?), limit);
    }

    Ok(Listing::default())
}

fn list_tar<R: Read>(reader: R, limit: usize) -> Result<Listing> {
    let mut archive = tar::Archive::new(reader);
    let mut entries = Vec::new();
    let mut total = 0;
    let read_err = |err: io::Error| io_err("Failed to read archive", err);

    for entry in archive.entries().map_err(read_err)? {
        let entry = entry.map_err(read_err)?;
        total += 1;
        if entries.len() < limit {
            entries.push(ListingEntry {
                name: entry
                    .path()
                    .map_err(read_err)?
                    .to_string_lossy()
                    .to_string(),
                size: entry.size(),
                is_dir: entry.header().entry_type().is_dir(),
            });
        }
    }

    Ok(Listing {
        entries,
        total,
        supported: true,
    })
}

fn find_program(name: &str) -> Option<PathBuf> {
    let file_name = if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    };

    std::env::var_os("PATH")
        .into_iter()
        .flat_map(|paths| std::env::split_paths(&paths).collect::<Vec<_>>())
        .map(|directory| directory.join(&file_name))
        .find(|candidate| candidate.is_file())
}

pub fn find_tesseract() -> Option<PathBuf> {
    find_program("tesseract").or_else(|| {
        cfg!(windows)
            .then(|| {
                ["ProgramFiles", "ProgramFiles(x86)"]
                    .into_iter()
                    .filter_map(std::env::var_os)
                    .map(|root| PathBuf::from(root).join("Tesseract-OCR/tesseract.exe"))
                    .find(|candidate| candidate.is_file())
            })
            .flatten()
    })
}

pub fn ocr_availability() -> OcrAvailability {
    let pdf_tools = find_program("pdftotext").is_some() && find_program("pdftoppm").is_some();
    let Some(tesseract) = find_tesseract() else {
        return OcrAvailability {
            available: false,
            version: None,
            languages: Vec::new(),
            pdf_tools,
        };
    };

    let Ok(version) = run_tool(&tesseract, &[OsStr::new("--version")], PROBE_TIMEOUT) else {
        return OcrAvailability {
            available: false,
            version: None,
            languages: Vec::new(),
            pdf_tools,
        };
    };
    let version = String::from_utf8_lossy(&version)
        .lines()
        .next()
        .map(|line| line.trim().to_string());
    let languages = run_tool(&tesseract, &[OsStr::new("--list-langs")], PROBE_TIMEOUT)
        .map(|output| parse_languages(&String::from_utf8_lossy(&output)))
        .unwrap_or_default();

    OcrAvailability {
        available: !languages.is_empty(),
        version,
        languages,
        pdf_tools,
    }
}

fn parse_languages(output: &str) -> Vec<String> {
    let mut languages = output
        .lines()
        .skip(1)
        .map(str::trim)
        .filter(|language| !language.is_empty() && *language != "osd")
        .map(str::to_string)
        .collect::<Vec<_>>();
    languages.sort();
    languages
}

/// Prefers Turkish and English when installed, otherwise the first language.
pub fn default_languages(installed: &[String]) -> Vec<String> {
    let preferred = ["tur", "eng"]
        .into_iter()
        .filter(|language| installed.iter().any(|item| item == language))
        .map(str::to_string)
        .collect::<Vec<_>>();

    if preferred.is_empty() {
        installed.first().cloned().into_iter().collect()
    } else {
        preferred
    }
}

fn run_tool(
    program: &Path,
    args: &[&OsStr],
    timeout: Duration,
) -> std::result::Result<Vec<u8>, String> {
    let tool = program
        .file_stem()
        .unwrap_or(program.as_os_str())
        .to_string_lossy()
        .to_string();
    let mut command = Command::new(program);
    command
        .args(args)
        .env("OMP_THREAD_LIMIT", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());

    // System tools must not load the libraries bundled inside an AppImage.
    if std::env::var_os("APPIMAGE").is_some() {
        command
            .env_remove("LD_LIBRARY_PATH")
            .env_remove("LD_PRELOAD");
    }

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = command
        .spawn()
        .map_err(|err| format!("Failed to start {tool}: {err}"))?;
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| format!("Failed to read {tool} output"))?;
    let reader = thread::spawn(move || {
        let mut output = Vec::new();
        let _ = stdout
            .by_ref()
            .take(MAX_TOOL_OUTPUT)
            .read_to_end(&mut output);
        let _ = io::copy(&mut stdout, &mut io::sink());
        output
    });
    let started = Instant::now();

    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() >= timeout => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = reader.join();
                return Err(format!("{tool} timed out"));
            }
            Ok(None) => thread::sleep(Duration::from_millis(25)),
            Err(err) => return Err(format!("Failed to run {tool}: {err}")),
        }
    };
    let output = reader
        .join()
        .map_err(|_| format!("Failed to read {tool} output"))?;

    if status.success() {
        Ok(output)
    } else {
        Err(format!("{tool} could not process this file"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::{write::SimpleFileOptions, ZipWriter};

    #[test]
    fn hash_detects_same_content_with_different_names() {
        let dir = tempfile::tempdir().unwrap();
        let first = dir.path().join("a.bin");
        let second = dir.path().join("b.bin");
        let third = dir.path().join("c.bin");
        fs::write(&first, "same").unwrap();
        fs::write(&second, "same").unwrap();
        fs::write(&third, "diff").unwrap();

        assert_eq!(hash_path(&first).unwrap(), hash_path(&second).unwrap());
        assert_ne!(hash_path(&first).unwrap().0, hash_path(&third).unwrap().0);
    }

    #[test]
    fn folder_hash_includes_relative_names() {
        let dir = tempfile::tempdir().unwrap();
        let first = dir.path().join("one");
        let second = dir.path().join("two");
        fs::create_dir_all(&first).unwrap();
        fs::create_dir_all(&second).unwrap();
        fs::write(first.join("a.txt"), "x").unwrap();
        fs::write(second.join("b.txt"), "x").unwrap();
        assert_ne!(hash_path(&first).unwrap().0, hash_path(&second).unwrap().0);
    }

    #[test]
    fn extracts_text_and_archive_names_from_folder() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("note.md"), "içerik burada").unwrap();
        let mut zip = ZipWriter::new(File::create(dir.path().join("pack.zip")).unwrap());
        zip.start_file("inner/rapor.pdf", SimpleFileOptions::default())
            .unwrap();
        zip.write_all(b"x").unwrap();
        zip.finish().unwrap();

        let result = extract(dir.path(), &OcrConfig::default());
        assert!(result.text.contains("içerik burada"));
        assert!(result.text.contains("inner/rapor.pdf"));
        assert_eq!(result.error, None);
    }

    #[test]
    fn lists_tar_gz_without_extracting() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bundle.tar.gz");
        let encoder = flate2::write::GzEncoder::new(
            File::create(&path).unwrap(),
            flate2::Compression::fast(),
        );
        let mut builder = tar::Builder::new(encoder);
        let mut header = tar::Header::new_gnu();
        header.set_size(3);
        header.set_mode(0o644);
        header.set_cksum();
        builder
            .append_data(&mut header, "docs/a.txt", &b"abc"[..])
            .unwrap();
        builder.into_inner().unwrap().finish().unwrap();

        let listing = list_archive(&path, 10).unwrap();
        assert_eq!(listing.total, 1);
        assert_eq!(listing.entries[0].name, "docs/a.txt");
    }

    #[test]
    fn read_text_does_not_split_multibyte_character() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.txt");
        fs::write(&path, "şşş").unwrap();
        let (text, truncated) = read_text(&path, 3).unwrap();
        assert_eq!(text, "ş");
        assert!(truncated);
    }

    #[test]
    fn language_defaults_prefer_turkish_and_english() {
        let installed = ["deu", "eng", "tur"].map(str::to_string);
        assert_eq!(default_languages(&installed), vec!["tur", "eng"]);
        assert_eq!(default_languages(&["deu".to_string()]), vec!["deu"]);
        assert_eq!(
            parse_languages("List of available languages (3):\neng\nosd\ntur\n"),
            vec!["eng", "tur"]
        );
    }

    // Serializes tests that write and then execute a script. A concurrent fork
    // could otherwise inherit the write handle and fail with "text file busy".
    #[cfg(unix)]
    static TOOL_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[cfg(unix)]
    fn fake_tool(dir: &Path, name: &str, body: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let script = dir.join(name);
        fs::write(&script, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        script
    }

    #[cfg(unix)]
    const FAKE_TESSERACT: &str = r#"[ "$2" = stdout ] && [ "$3" = -l ] && [ "$4" = tur+eng ] || exit 9
echo "TARANAN METİN""#;

    #[cfg(unix)]
    fn ocr_config(tesseract: PathBuf) -> OcrConfig {
        OcrConfig {
            tesseract: Some(tesseract),
            languages: vec!["tur".to_string(), "eng".to_string()],
        }
    }

    #[cfg(unix)]
    #[test]
    fn hung_tool_is_killed() {
        let _lock = TOOL_LOCK.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let script = fake_tool(dir.path(), "hang", "exec sleep 30");
        let started = Instant::now();
        let result = run_tool(&script, &[], Duration::from_millis(200));
        assert!(result.unwrap_err().contains("timed out"));
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    #[cfg(unix)]
    #[test]
    fn ocr_reads_images_with_selected_languages() {
        let _lock = TOOL_LOCK.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let tools = tempfile::tempdir().unwrap();
        let image = dir.path().join("scan.png");
        fs::write(&image, "image").unwrap();
        let config = ocr_config(fake_tool(tools.path(), "tesseract", FAKE_TESSERACT));

        let result = extract(&image, &config);
        assert_eq!(result.ocr, "TARANAN METİN");
        assert_eq!(result.error, None);
        assert_eq!(config.language_key(), "tur+eng");
    }

    #[cfg(unix)]
    #[test]
    fn ocr_failure_keeps_other_content() {
        let _lock = TOOL_LOCK.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let tools = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.png"), "image").unwrap();
        fs::write(dir.path().join("b.txt"), "okunan metin").unwrap();
        let config = ocr_config(fake_tool(tools.path(), "tesseract", "exit 1"));

        let result = extract(dir.path(), &config);
        assert!(result.text.contains("okunan metin"));
        assert!(result.error.unwrap().contains("a.png"));
    }

    #[cfg(unix)]
    #[test]
    fn scanned_pdf_goes_through_ocr() {
        if find_program("pdftotext").is_none() || find_program("pdftoppm").is_none() {
            return;
        }
        let _lock = TOOL_LOCK.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let tools = tempfile::tempdir().unwrap();
        let pdf = dir.path().join("scan.pdf");
        fs::write(
            &pdf,
            "%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n\
             2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n\
             3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 200]>>endobj\n\
             trailer<</Root 1 0 R>>\n",
        )
        .unwrap();
        let config = ocr_config(fake_tool(tools.path(), "tesseract", FAKE_TESSERACT));

        let result = extract(&pdf, &config);
        assert_eq!(result.ocr, "TARANAN METİN");
        assert_eq!(result.error, None);
        assert!(render_pdf_page(&pdf).is_some_and(|png| png.starts_with(b"\x89PNG")));
    }
}
