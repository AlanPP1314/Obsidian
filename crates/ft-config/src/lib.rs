//! Configuration compatible with `config/app_settings.json`.
//!
//! Loading semantics match the Python implementation: start from built-in
//! defaults, then overlay the JSON file. Unknown keys are preserved in
//! `extra` so saving never silently drops fields added by newer versions.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

pub const CURRENT_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AnalysisConfig {
    pub filter_pass_only: bool,
    pub target_test_items: Vec<u32>,
    pub auto_save_results: bool,
    pub output_format: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl Default for AnalysisConfig {
    fn default() -> Self {
        Self {
            filter_pass_only: true,
            target_test_items: vec![2, 3, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15],
            auto_save_results: true,
            output_format: "png".to_string(),
            extra: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiSettings {
    pub theme: String,
    pub language: String,
    pub font_size: u32,
    pub chart_dpi: u32,
    pub auto_refresh: bool,
    pub show_grid: bool,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            language: "zh_CN".to_string(),
            font_size: 10,
            chart_dpi: 300,
            auto_refresh: true,
            show_grid: true,
            extra: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PathConfig {
    pub data_directory: String,
    pub output_directory: String,
    pub temp_directory: String,
    pub config_directory: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl Default for PathConfig {
    fn default() -> Self {
        Self {
            data_directory: "Raw_data".to_string(),
            output_directory: "Output".to_string(),
            temp_directory: "Temp".to_string(),
            config_directory: "config".to_string(),
            extra: BTreeMap::new(),
        }
    }
}

impl PathConfig {
    /// Explicit side effect, called once at application startup. The original
    /// Python constructor created these directories as a side effect; keeping
    /// it explicit makes config loading testable.
    pub fn ensure_dirs(&self) -> Result<(), ConfigError> {
        for dir in [
            &self.data_directory,
            &self.output_directory,
            &self.temp_directory,
        ] {
            std::fs::create_dir_all(dir)?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub schema_version: u32,
    pub analysis: AnalysisConfig,
    pub ui: UiSettings,
    pub paths: PathConfig,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            analysis: AnalysisConfig::default(),
            ui: UiSettings::default(),
            paths: PathConfig::default(),
            extra: BTreeMap::new(),
        }
    }
}

impl AppConfig {
    pub fn default_path() -> PathBuf {
        PathBuf::from("config/app_settings.json")
    }

    pub fn load(path: impl AsRef<Path>) -> Result<Self, ConfigError> {
        let text = std::fs::read_to_string(path)?;
        Self::load_from_str(&text)
    }

    pub fn load_from_str(text: &str) -> Result<Self, ConfigError> {
        let mut config: Self = serde_json::from_str(text)?;
        if config.schema_version == 0 {
            config.schema_version = CURRENT_SCHEMA_VERSION;
        }
        Ok(config)
    }

    pub fn load_or_default(path: impl AsRef<Path>) -> Self {
        Self::load(path).unwrap_or_default()
    }

    pub fn to_json_string(&self) -> Result<String, ConfigError> {
        Ok(serde_json::to_string_pretty(self)?)
    }

    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), ConfigError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, self.to_json_string()?)?;
        Ok(())
    }

    pub fn ensure_dirs(&self) -> Result<(), ConfigError> {
        self.paths.ensure_dirs()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataSourceType {
    Local,
    Ftp,
    Database,
}

impl Default for DataSourceType {
    fn default() -> Self {
        Self::Local
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DataSourceConfig {
    pub name: String,
    pub source_type: DataSourceType,
    pub host: Option<String>,
    pub port: u16,
    pub username: Option<String>,
    pub password: Option<String>,
    pub database: Option<String>,
    pub database_type: String,
    pub local_path: Option<String>,
    pub file_filter: String,
    pub include_subfolders: bool,
    pub subfolder_depth: u8,
    pub is_default: bool,
    pub timeout: u64,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl Default for DataSourceConfig {
    fn default() -> Self {
        Self {
            name: String::new(),
            source_type: DataSourceType::Local,
            host: None,
            port: 21,
            username: None,
            password: None,
            database: None,
            database_type: "mysql".to_string(),
            local_path: None,
            file_filter: "*.csv".to_string(),
            include_subfolders: false,
            subfolder_depth: 1,
            is_default: false,
            timeout: 30,
            extra: BTreeMap::new(),
        }
    }
}

impl DataSourceConfig {
    pub fn display_name(&self) -> String {
        if self.name.is_empty() {
            match self.source_type {
                DataSourceType::Local => "本地文件".to_string(),
                DataSourceType::Ftp => "FTP 服务器".to_string(),
                DataSourceType::Database => "数据库".to_string(),
            }
        } else {
            self.name.clone()
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedConfigs {
    pub version: String,
    pub configs: Vec<DataSourceConfig>,
}

impl Default for SavedConfigs {
    fn default() -> Self {
        Self {
            version: "1.0".to_string(),
            configs: Vec::new(),
        }
    }
}

impl SavedConfigs {
    pub fn default_config(&self) -> Option<&DataSourceConfig> {
        self.configs
            .iter()
            .find(|c| c.is_default)
            .or_else(|| self.configs.first())
    }
}

/// Credential boundary. The desktop app should use the OS keychain; tests and
/// CLI use an in-memory store. Passwords are never written to JSON.
pub trait SecretStore {
    fn get(&self, key: &str) -> Option<String>;
    fn set(&mut self, key: &str, value: String) -> Result<(), String>;
    fn remove(&mut self, key: &str) -> Result<(), String>;
}

#[derive(Default)]
pub struct MemorySecretStore {
    values: BTreeMap<String, String>,
}

impl SecretStore for MemorySecretStore {
    fn get(&self, key: &str) -> Option<String> {
        self.values.get(key).cloned()
    }

    fn set(&mut self, key: &str, value: String) -> Result<(), String> {
        self.values.insert(key.to_string(), value);
        Ok(())
    }

    fn remove(&mut self, key: &str) -> Result<(), String> {
        self.values.remove(key);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_python_dataclasses() {
        let cfg = AppConfig::default();
        assert!(cfg.analysis.filter_pass_only);
        assert_eq!(
            cfg.analysis.target_test_items,
            vec![2, 3, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15]
        );
        assert_eq!(cfg.ui.theme, "dark");
        assert_eq!(cfg.ui.language, "zh_CN");
        assert_eq!(cfg.paths.data_directory, "Raw_data");
    }

    #[test]
    fn json_overrides_defaults_and_preserves_unknown_keys() {
        let text = r#"{
            "analysis": {"filter_pass_only": false, "output_format": "svg", "future_option": 7},
            "ui": {"theme": "light"},
            "unknown_root": {"x": 1}
        }"#;
        let cfg = AppConfig::load_from_str(text).unwrap();
        assert!(!cfg.analysis.filter_pass_only);
        assert_eq!(cfg.analysis.output_format, "svg");
        assert_eq!(
            cfg.analysis.extra.get("future_option").unwrap(),
            &serde_json::json!(7)
        );
        assert_eq!(cfg.ui.theme, "light");
        assert!(cfg.extra.contains_key("unknown_root"));
        let saved = cfg.to_json_string().unwrap();
        assert!(saved.contains("future_option"));
        assert!(saved.contains("unknown_root"));
    }
}
