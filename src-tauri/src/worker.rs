//! Background content indexing, including optional OCR.

use forgetag_core::Result;
use forgetag_db::{Catalog, IndexResult};
use forgetag_indexer::extract::{self, OcrConfig};
use serde::Serialize;
use std::{
    path::{Path, PathBuf},
    sync::mpsc::Receiver,
    thread,
};
use tauri::{AppHandle, Emitter};

pub const OCR_ENABLED: &str = "ocr.enabled";
pub const OCR_LANGUAGES: &str = "ocr.languages";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct IndexProgress {
    pending: u32,
    current: Option<String>,
}

/// Saved OCR choice, limited to languages that are still installed.
pub fn stored_ocr_settings(catalog: &Catalog, installed: &[String]) -> Result<(bool, Vec<String>)> {
    let enabled = catalog.setting(OCR_ENABLED)?.as_deref() != Some("0");
    let selected = catalog
        .setting(OCR_LANGUAGES)?
        .map(|value| {
            value
                .split('+')
                .filter(|language| installed.iter().any(|item| item == language))
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .filter(|languages| !languages.is_empty())
        .unwrap_or_else(|| extract::default_languages(installed));

    Ok((enabled, selected))
}

fn ocr_config(catalog: &Catalog) -> Result<OcrConfig> {
    let availability = extract::ocr_availability();
    let (enabled, languages) = stored_ocr_settings(catalog, &availability.languages)?;

    Ok(
        if enabled && availability.available && !languages.is_empty() {
            OcrConfig {
                tesseract: extract::find_tesseract(),
                languages,
            }
        } else {
            OcrConfig::default()
        },
    )
}

pub fn spawn(app: AppHandle, catalog_path: PathBuf, wake: Receiver<()>) {
    thread::spawn(move || {
        let Ok(mut catalog) = Catalog::open(&catalog_path) else {
            return;
        };

        while wake.recv().is_ok() {
            while wake.try_recv().is_ok() {}
            let _ = run_batch(&app, &mut catalog);
        }
    });
}

fn run_batch(app: &AppHandle, catalog: &mut Catalog) -> Result<()> {
    let ocr = ocr_config(catalog)?;
    let languages = ocr.language_key();
    if !languages.is_empty() {
        catalog.requeue_for_ocr(&languages)?;
    }

    let mut processed = 0;

    while let Some(row) = catalog.next_pending()? {
        let _ = app.emit(
            "index-progress",
            IndexProgress {
                pending: catalog.pending_count()?,
                current: Some(row.item.title.clone()),
            },
        );

        let extraction = extract::extract(Path::new(&row.item.managed_path), &ocr);
        catalog.store_index(&IndexResult {
            id: row.item.id,
            content_stamp: row.item.content_stamp,
            size: extraction.size,
            hash: extraction.hash,
            extracted: extraction.text,
            ocr: extraction.ocr,
            ocr_languages: languages.clone(),
            error: extraction.error,
        })?;
        processed += 1;
    }

    // Only announce real changes: listeners refresh the library, and a refresh
    // wakes this worker.
    if processed > 0 {
        let _ = app.emit(
            "index-progress",
            IndexProgress {
                pending: 0,
                current: None,
            },
        );
        let _ = app.emit("library-changed", ());
    }

    Ok(())
}
