use std::fs;
use std::path::{Path, PathBuf};

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::document::atomic_write;

pub const DEFAULT_FONT_SIZE: f32 = 15.0;
pub const MIN_FONT_SIZE: f32 = 10.0;
pub const MAX_FONT_SIZE: f32 = 32.0;

/// User preferences persisted to `settings.json` in the OS config directory.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub font_size: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            font_size: DEFAULT_FONT_SIZE,
        }
    }
}

impl Settings {
    /// Returns the OS-appropriate config file path for Writelet.
    pub fn config_path() -> Option<PathBuf> {
        ProjectDirs::from("", "", "writelet").map(|dirs| dirs.config_dir().join("settings.json"))
    }

    /// Loads settings from the default OS config path, falling back to defaults
    /// if the path is unavailable, missing, unreadable, or contains invalid JSON.
    pub fn load_default() -> Self {
        match Self::config_path() {
            Some(path) => Self::load_from(&path),
            None => Self::default(),
        }
    }

    /// Loads settings from `path`, falling back to defaults on missing or broken files.
    pub fn load_from(path: &Path) -> Self {
        let Ok(raw) = fs::read_to_string(path) else {
            return Self::default();
        };
        let Ok(mut settings) = serde_json::from_str::<Self>(&raw) else {
            return Self::default();
        };
        settings.sanitize();
        settings
    }

    /// Persists settings to the default OS config path atomically.
    pub fn save_default(&self) -> Result<(), String> {
        let path = Self::config_path()
            .ok_or_else(|| "Could not determine the OS configuration directory.".to_owned())?;
        self.save_to(&path)
    }

    /// Persists settings to `path` atomically, creating parent directories if needed.
    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|err| {
                format!(
                    "Could not create settings folder \"{}\".\n\n{err}",
                    parent.display()
                )
            })?;
        }

        let mut sanitized = self.clone();
        sanitized.sanitize();
        let json = serde_json::to_string_pretty(&sanitized)
            .map_err(|err| format!("Could not serialize settings.\n\n{err}"))?;
        atomic_write(path, &json).map_err(|err| {
            format!(
                "Could not save settings to \"{}\".\n\n{err}",
                path.display()
            )
        })
    }

    /// Sets the editor font size clamped to `[MIN_FONT_SIZE, MAX_FONT_SIZE]`.
    pub fn set_font_size(&mut self, size: f32) {
        self.font_size = sanitize_font_size(size);
    }

    /// Increases the font size by `step`, clamped at `MAX_FONT_SIZE`.
    pub fn increase_font_size(&mut self, step: f32) {
        self.set_font_size(self.font_size + step);
    }

    /// Decreases the font size by `step`, clamped at `MIN_FONT_SIZE`.
    pub fn decrease_font_size(&mut self, step: f32) {
        self.set_font_size(self.font_size - step);
    }

    /// Resets the font size to `DEFAULT_FONT_SIZE`.
    pub fn reset_font_size(&mut self) {
        self.font_size = DEFAULT_FONT_SIZE;
    }

    fn sanitize(&mut self) {
        self.font_size = sanitize_font_size(self.font_size);
    }
}

fn sanitize_font_size(size: f32) -> f32 {
    if size.is_finite() {
        size.round().clamp(MIN_FONT_SIZE, MAX_FONT_SIZE)
    } else {
        DEFAULT_FONT_SIZE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_settings_path(label: &str) -> (PathBuf, PathBuf) {
        let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("writelet-cfg-{label}-{}-{id}", std::process::id()));
        let path = dir.join("settings.json");
        (dir, path)
    }

    #[test]
    fn missing_file_returns_defaults() {
        let (dir, path) = temp_settings_path("missing");
        assert_eq!(Settings::load_from(&path), Settings::default());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn broken_json_returns_defaults() {
        let (dir, path) = temp_settings_path("broken");
        fs::create_dir_all(&dir).unwrap();
        fs::write(&path, "{ not valid json").unwrap();
        assert_eq!(Settings::load_from(&path), Settings::default());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_and_load_roundtrip_and_clamping() {
        let (dir, path) = temp_settings_path("roundtrip");
        let mut settings = Settings::default();
        settings.set_font_size(22.0);
        settings.save_to(&path).unwrap();

        let loaded = Settings::load_from(&path);
        assert_eq!(loaded.font_size, 22.0);

        fs::write(&path, r#"{"font_size": 999}"#).unwrap();
        assert_eq!(Settings::load_from(&path).font_size, MAX_FONT_SIZE);

        fs::write(&path, r#"{"font_size": 2}"#).unwrap();
        assert_eq!(Settings::load_from(&path).font_size, MIN_FONT_SIZE);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn increase_decrease_reset_font_size() {
        let mut s = Settings::default();
        assert_eq!(s.font_size, DEFAULT_FONT_SIZE);
        s.increase_font_size(1.0);
        assert_eq!(s.font_size, 16.0);
        s.decrease_font_size(2.0);
        assert_eq!(s.font_size, 14.0);
        s.reset_font_size();
        assert_eq!(s.font_size, DEFAULT_FONT_SIZE);
    }
}
