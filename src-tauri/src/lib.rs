mod commands;
mod library;
mod reveal;
mod worker;

use commands::AppState;
use forgetag_db::Catalog;
use library::Library;
use std::sync::{mpsc, Mutex};
use tauri::Manager;

const APP_ICON: &[u8] = include_bytes!("../icons/icon.png");

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                if let Ok(icon) = tauri::image::Image::from_bytes(APP_ICON) {
                    let _ = window.set_icon(icon);
                }
            }

            let library = Library::new(&library::home_dir()?)?;
            let catalog_path = app.path().app_local_data_dir()?.join("catalog.db");
            let catalog = Catalog::open_or_rebuild(&catalog_path)?;
            let (indexer, wake) = mpsc::channel();
            worker::spawn(app.handle().clone(), catalog_path, wake);
            let _ = indexer.send(());
            app.manage(AppState {
                library,
                catalog: Mutex::new(catalog),
                indexer,
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::classify_import_path,
            commands::export_library,
            commands::find_duplicates,
            commands::import_item,
            commands::import_library_archive,
            commands::item_image,
            commands::item_preview,
            commands::list_items,
            commands::ocr_settings,
            commands::open_external_url,
            commands::reindex_library,
            commands::reveal_item,
            commands::search_items,
            commands::set_ocr_settings,
            commands::trash_item,
            commands::update_item,
            commands::update_target
        ])
        .run(tauri::generate_context!())
        .expect("failed to run forgetag");
}
