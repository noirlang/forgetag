//! Shows a library item in the system file manager and opens external URLs.
//!
//! On Linux, `xdg-open` follows the `inode/directory` default, which is often a
//! code editor, so it is only used when that default really is a file manager.

use forgetag_core::{ForgetagError, Result};
use std::path::Path;

pub fn show(path: &Path) -> Result<()> {
    let path = path
        .canonicalize()
        .map_err(|err| ForgetagError::NotFound(format!("Item location not found: {err}")))?;

    #[cfg(target_os = "linux")]
    return linux::show(&path);

    #[cfg(target_os = "macos")]
    {
        use std::process::{Command, Stdio};
        Command::new("open")
            .arg("-R")
            .arg(&path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|err| ForgetagError::Internal(format!("Failed to open folder: {err}")))?;
        return Ok(());
    }

    #[cfg(target_os = "windows")]
    {
        use std::process::{Command, Stdio};
        let arg = format!("/select,{}", path.display());
        Command::new("explorer")
            .arg(arg)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|err| ForgetagError::Internal(format!("Failed to open folder: {err}")))?;
        return Ok(());
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = path;
        Err(ForgetagError::Internal(
            "Unsupported platform for revealing files.".to_string(),
        ))
    }
}

pub fn open_url(url: &str) -> Result<()> {
    use std::process::{Command, Stdio};

    #[cfg(target_os = "linux")]
    let mut cmd = {
        let mut c = Command::new("xdg-open");
        c.arg(url);
        if std::env::var_os("APPIMAGE").is_some() {
            c.env_remove("LD_LIBRARY_PATH").env_remove("LD_PRELOAD");
        }
        c
    };

    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = Command::new("open");
        c.arg(url);
        c
    };

    #[cfg(target_os = "windows")]
    let mut cmd = {
        let mut c = Command::new("cmd");
        c.args(["/C", "start", "", url]);
        c
    };

    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|err| ForgetagError::Internal(format!("Failed to open URL: {err}")))?;
    std::thread::spawn(move || child.wait());
    Ok(())
}

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use std::{
        env, fs,
        path::PathBuf,
        process::{Command, Stdio},
        thread,
    };

    const FILE_MANAGER_BUS: &str = "org.freedesktop.FileManager1";
    const FILE_MANAGER_PATH: &str = "/org/freedesktop/FileManager1";
    const FILE_MANAGERS: [&str; 11] = [
        "nautilus",
        "dolphin",
        "nemo",
        "thunar",
        "pcmanfm-qt",
        "pcmanfm",
        "caja",
        "cosmic-files",
        "krusader",
        "doublecmd",
        "spacefm",
    ];

    pub fn show(path: &Path) -> Result<()> {
        if show_with_dbus(path).is_ok() {
            return Ok(());
        }

        let folder = if path.is_dir() {
            path
        } else {
            path.parent().unwrap_or(path)
        };

        if let Some(program) = FILE_MANAGERS.iter().find(|name| on_path(name)) {
            return spawn(program, folder);
        }

        if default_handler_is_file_manager() {
            return spawn("xdg-open", folder);
        }

        Err(ForgetagError::NotFound(format!(
            "No file manager found. Item location: {}",
            folder.display()
        )))
    }

    fn show_with_dbus(path: &Path) -> std::result::Result<(), String> {
        let uri = url::Url::from_file_path(path)
            .map_err(|_| "Invalid item path".to_string())?
            .to_string();

        thread::spawn(move || {
            let connection =
                zbus::blocking::Connection::session().map_err(|err| err.to_string())?;
            connection
                .call_method(
                    Some(FILE_MANAGER_BUS),
                    FILE_MANAGER_PATH,
                    Some(FILE_MANAGER_BUS),
                    "ShowItems",
                    &(vec![uri.as_str()], ""),
                )
                .map(|_| ())
                .map_err(|err| err.to_string())
        })
        .join()
        .map_err(|_| "File manager call failed".to_string())?
    }

    fn on_path(program: &str) -> bool {
        env::var_os("PATH").is_some_and(|paths| {
            env::split_paths(&paths).any(|directory| directory.join(program).is_file())
        })
    }

    fn spawn(program: &str, folder: &Path) -> Result<()> {
        let mut command = Command::new(program);
        command
            .arg(folder)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        if env::var_os("APPIMAGE").is_some() {
            command
                .env_remove("LD_LIBRARY_PATH")
                .env_remove("LD_PRELOAD");
        }

        let mut child = command
            .spawn()
            .map_err(|err| ForgetagError::Internal(format!("Failed to open folder: {err}")))?;
        thread::spawn(move || child.wait());
        Ok(())
    }

    fn default_handler_is_file_manager() -> bool {
        let Ok(output) = Command::new("xdg-mime")
            .args(["query", "default", "inode/directory"])
            .stderr(Stdio::null())
            .output()
        else {
            return false;
        };
        let handler = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if handler.is_empty() || handler.contains(['/', '\\']) {
            return false;
        }

        application_dirs()
            .into_iter()
            .map(|directory| directory.join(&handler))
            .find_map(|path| fs::read_to_string(path).ok())
            .is_some_and(|entry| desktop_entry_is_file_manager(&entry))
    }

    fn application_dirs() -> Vec<PathBuf> {
        let data_home = env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")));
        let data_dirs = env::var("XDG_DATA_DIRS")
            .ok()
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "/usr/local/share:/usr/share".to_string());

        data_home
            .into_iter()
            .chain(data_dirs.split(':').map(PathBuf::from))
            .map(|directory| directory.join("applications"))
            .collect()
    }

    fn desktop_entry_is_file_manager(entry: &str) -> bool {
        entry
            .lines()
            .find_map(|line| line.strip_prefix("Categories="))
            .is_some_and(|categories| categories.split(';').any(|value| value == "FileManager"))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn code_editors_are_not_file_managers() {
            let codium = "[Desktop Entry]\nName=VSCodium\nCategories=TextEditor;Development;IDE;\n";
            let nautilus =
                "[Desktop Entry]\nName=Files\nCategories=GNOME;GTK;Utility;FileManager;\n";
            assert!(!desktop_entry_is_file_manager(codium));
            assert!(desktop_entry_is_file_manager(nautilus));
        }

        struct FakeFileManager(std::sync::Arc<std::sync::Mutex<Vec<String>>>);

        #[zbus::interface(name = "org.freedesktop.FileManager1")]
        impl FakeFileManager {
            fn show_items(&self, uris: Vec<String>, _startup_id: String) {
                self.0.lock().unwrap().extend(uris);
            }
        }

        #[test]
        #[ignore = "run with FORGETAG_TEST_PRIVATE_BUS=1 under dbus-run-session"]
        fn shows_item_through_file_manager_service() {
            assert!(env::var_os("FORGETAG_TEST_PRIVATE_BUS").is_some());
            let calls = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
            let _service = zbus::blocking::connection::Builder::session()
                .unwrap()
                .name(FILE_MANAGER_BUS)
                .unwrap()
                .serve_at(FILE_MANAGER_PATH, FakeFileManager(calls.clone()))
                .unwrap()
                .build()
                .unwrap();
            let dir = tempfile::tempdir().unwrap();
            let folder = dir.path().join("klasör a");
            fs::create_dir_all(&folder).unwrap();
            let file = folder.join("ş.txt");
            fs::write(&file, "x").unwrap();

            show_with_dbus(&file).unwrap();

            let calls = calls.lock().unwrap();
            assert_eq!(calls.len(), 1);
            assert!(
                calls[0].ends_with("/klas%C3%B6r%20a/%C5%9F.txt"),
                "{}",
                calls[0]
            );
        }
    }
}
