//! Persisted UI preferences (theme and language) stored in the user's config directory.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemePreference {
    #[default]
    System,
    Dark,
    Light,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LocalePreference {
    #[default]
    System,
    Tr,
    En,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct UiPreferences {
    pub theme: ThemePreference,
    pub locale: LocalePreference,
}

impl UiPreferences {
    fn path() -> Option<PathBuf> {
        dirs::config_dir().map(|dir| dir.join("forgetag").join("ui-state.json"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::path() else {
            return Self::default();
        };
        std::fs::read_to_string(path)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let Some(path) = Self::path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, json);
        }
    }
}

/// Best-effort system dark-mode detection when `ThemePreference::System` is active.
pub fn detect_system_dark() -> bool {
    #[cfg(target_os = "linux")]
    {
        if let Ok(output) = std::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "color-scheme"])
            .output()
        {
            let text = String::from_utf8_lossy(&output.stdout).to_lowercase();
            if text.contains("prefer-light") {
                return false;
            }
            if text.contains("prefer-dark") {
                return true;
            }
        }
        if let Ok(theme) = std::env::var("GTK_THEME") {
            if theme.to_lowercase().contains("light") {
                return false;
            }
            if theme.to_lowercase().contains("dark") {
                return true;
            }
        }
        true
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("defaults")
            .args(["read", "-g", "AppleInterfaceStyle"])
            .output()
            .map(|o| {
                String::from_utf8_lossy(&o.stdout)
                    .trim()
                    .eq_ignore_ascii_case("Dark")
            })
            .unwrap_or(true)
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        true
    }
}
