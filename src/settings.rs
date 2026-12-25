//! User settings: one serde struct saved as JSON, with a schema version and step-by-step migrations.
//!
//! Adding a field: add it with a default (thanks to `#[serde(default)]` old files still load).
//! Changing the meaning or shape of a field: bump `SCHEMA_VERSION` and add a step in `migrate_step`.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const SCHEMA_VERSION: u32 = 1;
const FILE: &str = "settings.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub schema_version: u32,
    pub theme: ThemeChoice,
    pub auto_check_updates: bool,
    /// Unix seconds of the last update check.
    pub last_update_check: Option<u64>,
    /// A version the user chose to skip; newer versions still show the banner.
    pub skipped_version: Option<String>,
    /// Version that was running before the last update, for "Restore previous version".
    pub previous_version: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            theme: ThemeChoice::System,
            auto_check_updates: true,
            last_update_check: None,
            skipped_version: None,
            previous_version: None,
        }
    }
}

pub fn path(config_dir: &Path) -> PathBuf {
    config_dir.join(FILE)
}

impl Settings {
    /// Loads settings, migrating older files. A missing or unreadable file gives defaults (and is logged).
    pub fn load(file: &Path) -> Self {
        let Ok(text) = std::fs::read_to_string(file) else {
            return Self::default();
        };
        match Self::from_json(&text, file) {
            Ok(s) => s,
            Err(e) => {
                tracing::error!("settings unreadable, using defaults: {e:#}");
                let _ = std::fs::rename(file, file.with_extension("corrupt.json"));
                Self::default()
            }
        }
    }

    fn from_json(text: &str, file: &Path) -> Result<Self> {
        let mut value: Value = serde_json::from_str(text).context("parsing settings JSON")?;
        let version = value
            .get("schema_version")
            .and_then(Value::as_u64)
            .unwrap_or(0) as u32;
        if version < SCHEMA_VERSION {
            // Keep the pre-migration file so a rollback to an older version can restore it.
            let backup = file.with_extension(format!("v{version}.bak.json"));
            std::fs::write(&backup, text)
                .with_context(|| format!("writing {}", backup.display()))?;
            migrate(&mut value, version);
        }
        serde_json::from_value(value).context("reading settings fields")
    }

    /// Writes atomically (temp file + rename) so a crash never leaves a half-written file.
    pub fn save(&self, file: &Path) -> Result<()> {
        let tmp = file.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(self)?)?;
        std::fs::rename(&tmp, file)?;
        Ok(())
    }
}

/// Runs migrations from `from` up to `SCHEMA_VERSION`, one step at a time.
pub fn migrate(value: &mut Value, from: u32) {
    for version in from..SCHEMA_VERSION {
        migrate_step(value, version);
    }
    value["schema_version"] = SCHEMA_VERSION.into();
}

// A `match` so each new schema version adds one arm: `1 => { … }` migrates v1 to v2, and so on.
#[allow(clippy::single_match)]
fn migrate_step(value: &mut Value, from: u32) {
    match from {
        // v0 (before schema_version existed) stored the theme as a bool `dark_mode`.
        0 => {
            if let Some(dark) = value.get("dark_mode").and_then(Value::as_bool) {
                value["theme"] = if dark { "Dark" } else { "Light" }.into();
            }
            if let Some(obj) = value.as_object_mut() {
                obj.remove("dark_mode");
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_file(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("settings-test-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir.join(FILE)
    }

    #[test]
    fn round_trip() {
        let file = temp_file("roundtrip");
        let s = Settings {
            theme: ThemeChoice::Dark,
            skipped_version: Some("1.2.3".into()),
            ..Default::default()
        };
        s.save(&file).unwrap();
        assert_eq!(Settings::load(&file), s);
    }

    #[test]
    fn missing_fields_use_defaults_and_unknown_fields_are_ignored() {
        let file = temp_file("partial");
        let s = Settings::from_json(
            r#"{"schema_version":1,"theme":"Light","from_the_future":42}"#,
            &file,
        )
        .unwrap();
        assert_eq!(s.theme, ThemeChoice::Light);
        assert!(s.auto_check_updates);
    }

    #[test]
    fn migrates_v0_and_keeps_backup() {
        let file = temp_file("v0");
        let s = Settings::from_json(r#"{"dark_mode":true}"#, &file).unwrap();
        assert_eq!(s.theme, ThemeChoice::Dark);
        assert_eq!(s.schema_version, SCHEMA_VERSION);
        assert!(file.with_extension("v0.bak.json").exists());
    }

    #[test]
    fn corrupt_file_gives_defaults() {
        let file = temp_file("corrupt");
        std::fs::write(&file, "{not json").unwrap();
        assert_eq!(Settings::load(&file), Settings::default());
        assert!(file.with_extension("corrupt.json").exists());
    }
}
