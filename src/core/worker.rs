//! Background content indexing, including optional OCR.

use forgetag_core::Result;
use forgetag_db::{Catalog, IndexResult};
use forgetag_indexer::extract::{self, OcrConfig};
use std::{
    path::{Path, PathBuf},
    sync::mpsc::{Receiver, Sender},
    thread,
};

pub const OCR_ENABLED: &str = "ocr.enabled";
pub const OCR_LANGUAGES: &str = "ocr.languages";

#[derive(Debug, Clone)]
pub struct IndexProgress {
    pub pending: u32,
    pub current: Option<String>,
}

#[derive(Debug, Clone)]
pub enum WorkerEvent {
    IndexProgress(IndexProgress),
    LibraryChanged,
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

pub fn spawn(catalog_path: PathBuf, wake: Receiver<()>, events: Sender<WorkerEvent>) {
    thread::spawn(move || {
        let Ok(mut catalog) = Catalog::open(&catalog_path) else {
            return;
        };

        while wake.recv().is_ok() {
            while wake.try_recv().is_ok() {}
            let _ = run_batch(&events, &mut catalog);
        }
    });
}

fn run_batch(events: &Sender<WorkerEvent>, catalog: &mut Catalog) -> Result<()> {
    let ocr = ocr_config(catalog)?;
    let languages = ocr.language_key();
    if !languages.is_empty() {
        catalog.requeue_for_ocr(&languages)?;
    }

    let mut processed = 0;

    while let Some(row) = catalog.next_pending()? {
        let _ = events.send(WorkerEvent::IndexProgress(IndexProgress {
            pending: catalog.pending_count()?,
            current: Some(row.item.title.clone()),
        }));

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

    if processed > 0 {
        let _ = events.send(WorkerEvent::IndexProgress(IndexProgress {
            pending: 0,
            current: None,
        }));
        let _ = events.send(WorkerEvent::LibraryChanged);
    }

    Ok(())
}
