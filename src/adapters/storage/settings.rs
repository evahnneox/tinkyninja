use std::fs;
use std::path::PathBuf;

use crate::application::ports::SettingsRepository;
use crate::domain::settings::Settings;

fn app_dir() -> PathBuf {
    std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(".")).join("TinkyNinja")
}

/// Configuración en un archivo TOML.
pub struct TomlSettings {
    path: PathBuf,
}

impl TomlSettings {
    pub fn new() -> Self {
        TomlSettings { path: app_dir().join("settings.toml") }
    }
}

impl SettingsRepository for TomlSettings {
    fn load(&self) -> (Settings, Option<String>) {
        let (mut s, warning) = match fs::read_to_string(&self.path) {
            Err(_) => (Settings::default(), None),
            Ok(text) => match toml::from_str(&text) {
                Ok(s) => (s, None),
                Err(e) => (Settings::default(), Some(format!("Configuración dañada, se usan valores por defecto: {e}"))),
            },
        };
        if s.storage_dir.as_os_str().is_empty() {
            s.storage_dir = app_dir().join("macros");
        }
        (s, warning)
    }

    fn save(&self, s: &Settings) -> Result<(), String> {
        fs::create_dir_all(self.path.parent().unwrap()).map_err(|e| e.to_string())?;
        let text = toml::to_string_pretty(s).map_err(|e| e.to_string())?;
        let tmp = self.path.with_extension("toml.tmp");
        fs::write(&tmp, text).map_err(|e| format!("No se pudo guardar la configuración: {e}"))?;
        fs::rename(&tmp, &self.path).map_err(|e| format!("No se pudo guardar la configuración: {e}"))
    }
}
