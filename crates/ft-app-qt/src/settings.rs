//! Persistent application settings for Obsidian.
//!
//! Stored as JSON under `%APPDATA%\Obsidian\settings\settings.json` on
//! Windows (overridable through `OBSIDIAN_CONFIG_DIR` for portable installs
//! and tests).

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const APP_NAME: &str = "Obsidian";
pub const DEFAULT_UPDATE_SOURCE: &str =
    "https://api.github.com/repos/AlanPP1314/Obsidian/releases/latest";
pub const DEFAULT_THEME: &str = "light";
pub const DEFAULT_LANGUAGE: &str = "zh-CN";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AppSettings {
    pub theme: String,
    pub language: String,
    pub update_source: String,
    pub auto_check_updates: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: DEFAULT_THEME.to_string(),
            language: DEFAULT_LANGUAGE.to_string(),
            update_source: DEFAULT_UPDATE_SOURCE.to_string(),
            auto_check_updates: true,
        }
    }
}

impl AppSettings {
    /// Clamp externally provided values to the supported set.
    pub fn normalized(mut self) -> Self {
        self.theme = match self.theme.trim() {
            "dark" => "dark",
            "system" => "system",
            _ => DEFAULT_THEME,
        }
        .to_string();
        self.language = if self.language.trim() == "en-US" {
            "en-US"
        } else {
            DEFAULT_LANGUAGE
        }
        .to_string();
        self.update_source = self.update_source.trim().to_string();
        self
    }

    /// Empty update source falls back to the official GitHub release feed.
    pub fn effective_update_source(&self) -> &str {
        let trimmed = self.update_source.trim();
        if trimmed.is_empty() {
            DEFAULT_UPDATE_SOURCE
        } else {
            trimmed
        }
    }

    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str::<AppSettings>(text)
            .map(AppSettings::normalized)
            .map_err(|err| format!("设置解析失败：{err}"))
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string())
    }

    pub fn config_dir() -> PathBuf {
        if let Ok(dir) = std::env::var("OBSIDIAN_CONFIG_DIR") {
            let trimmed = dir.trim();
            if !trimmed.is_empty() {
                return PathBuf::from(trimmed);
            }
        }
        #[cfg(windows)]
        {
            if let Ok(appdata) = std::env::var("APPDATA") {
                let trimmed = appdata.trim();
                if !trimmed.is_empty() {
                    return PathBuf::from(trimmed).join(APP_NAME).join("settings");
                }
            }
        }
        if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
            let trimmed = xdg.trim();
            if !trimmed.is_empty() {
                return PathBuf::from(trimmed).join("obsidian");
            }
        }
        std::env::var("HOME")
            .or_else(|_| std::env::var("USERPROFILE"))
            .map(|home| PathBuf::from(home).join(".config").join("obsidian"))
            .unwrap_or_else(|_| std::env::temp_dir().join("obsidian-config"))
    }

    pub fn config_path() -> PathBuf {
        Self::config_dir().join("settings.json")
    }

    pub fn load() -> Self {
        Self::load_from(&Self::config_path())
    }

    /// Missing or malformed files fall back to defaults without blocking startup.
    pub fn load_from(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|text| Self::from_json(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        self.save_to(&Self::config_path())
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|err| format!("无法创建设置目录：{err}"))?;
        }
        let text =
            serde_json::to_string_pretty(self).map_err(|err| format!("设置序列化失败：{err}"))?;
        let tmp_path = path.with_extension("json.tmp");
        std::fs::write(&tmp_path, &text).map_err(|err| format!("设置写入失败：{err}"))?;
        if std::fs::rename(&tmp_path, path).is_err() {
            let _ = std::fs::remove_file(&tmp_path);
            std::fs::write(path, &text).map_err(|err| format!("设置写入失败：{err}"))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("obsidian-settings-{}-{}", process_id(), tag));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("settings.json")
    }

    fn process_id() -> u32 {
        std::process::id()
    }

    #[test]
    fn defaults_are_valid_and_use_official_source() {
        let settings = AppSettings::default();
        assert_eq!(settings.theme, "light");
        assert_eq!(settings.language, "zh-CN");
        assert!(settings.auto_check_updates);
        assert_eq!(settings.effective_update_source(), DEFAULT_UPDATE_SOURCE);
        let parsed = AppSettings::from_json(&settings.to_json()).unwrap();
        assert_eq!(parsed, settings);
    }

    #[test]
    fn normalized_clamps_unknown_values_and_trims_source() {
        let settings = AppSettings::from_json(
            r#"{"theme":"neon","language":"fr-FR","updateSource":"  https://example.com/latest.json  ","autoCheckUpdates":false}"#,
        )
        .unwrap();
        assert_eq!(settings.theme, "light");
        assert_eq!(settings.language, "zh-CN");
        assert_eq!(settings.update_source, "https://example.com/latest.json");
        assert!(!settings.auto_check_updates);
    }

    #[test]
    fn empty_update_source_falls_back_to_default() {
        let settings = AppSettings {
            update_source: "   ".to_string(),
            ..AppSettings::default()
        };
        assert_eq!(settings.effective_update_source(), DEFAULT_UPDATE_SOURCE);
    }

    #[test]
    fn save_and_load_roundtrip() {
        let path = temp_path("roundtrip");
        let settings = AppSettings {
            theme: "dark".to_string(),
            language: "en-US".to_string(),
            update_source: "https://mirror.example.com/obsidian.json".to_string(),
            auto_check_updates: false,
        };
        settings.save_to(&path).unwrap();
        assert_eq!(AppSettings::load_from(&path), settings);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn malformed_file_falls_back_to_default() {
        let path = temp_path("malformed");
        std::fs::write(&path, "not json").unwrap();
        assert_eq!(AppSettings::load_from(&path), AppSettings::default());
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn invalid_json_reports_error() {
        let err = AppSettings::from_json("{oops").unwrap_err();
        assert!(err.contains("设置解析失败"));
    }
}
