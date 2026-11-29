use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

use crate::autoclicker::config::ClickerConfig;
use crate::input::hotkeys::{Action, Hotkey};
use crate::recorder::playback::PlaybackOptions;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Hotkeys {
    pub toggle_clicker: Hotkey,
    pub start_recording: Hotkey,
    pub start: Hotkey,
    pub stop: Hotkey,
    pub toggle_pause: Hotkey,
    pub emergency: Hotkey,
}

impl Default for Hotkeys {
    fn default() -> Self {
        Hotkeys {
            toggle_clicker: Hotkey::key(0x75),  // F6
            start_recording: Hotkey::key(0x76), // F7
            start: Hotkey::key(0x77),           // F8
            stop: Hotkey::key(0x78),            // F9
            toggle_pause: Hotkey::key(0x7A),    // F11
            emergency: Hotkey::key(0x13),    // Pausa
        }
    }
}

impl Hotkeys {
    pub fn get_mut(&mut self, a: Action) -> &mut Hotkey {
        match a {
            Action::ToggleClicker => &mut self.toggle_clicker,
            Action::StartRecording => &mut self.start_recording,
            Action::Start => &mut self.start,
            Action::Stop => &mut self.stop,
            Action::TogglePause => &mut self.toggle_pause,
            Action::Emergency => &mut self.emergency,
        }
    }

    pub fn bindings(&self) -> Vec<(Action, Hotkey)> {
        let mut h = self.clone();
        Action::ALL.iter().map(|&a| (a, *h.get_mut(a))).collect()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub start_minimized: bool,
    pub dark_theme: bool,
    /// Al cerrar la ventana: minimizar (las hotkeys siguen activas) en vez de salir.
    pub close_to_minimize: bool,
    pub storage_dir: PathBuf,
    /// Seguridad: intervalo mínimo que acepta el autoclicker.
    pub min_interval_ms: u64,
    pub hotkeys: Hotkeys,
    pub clicker: ClickerConfig,
    pub playback: PlaybackOptions,
}

fn app_dir() -> PathBuf {
    std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(".")).join("TinkyNinja")
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            start_minimized: false,
            dark_theme: true,
            close_to_minimize: false,
            storage_dir: app_dir().join("macros"),
            min_interval_ms: 1,
            hotkeys: Hotkeys::default(),
            clicker: ClickerConfig::default(),
            playback: PlaybackOptions::default(),
        }
    }
}

impl Settings {
    pub fn path() -> PathBuf {
        app_dir().join("settings.toml")
    }

    /// Devuelve la configuración y un aviso si el archivo existía pero no se pudo leer.
    pub fn load() -> (Settings, Option<String>) {
        match fs::read_to_string(Self::path()) {
            Err(_) => (Settings::default(), None),
            Ok(text) => match toml::from_str(&text) {
                Ok(s) => (s, None),
                Err(e) => (Settings::default(), Some(format!("Configuración dañada, se usan valores por defecto: {e}"))),
            },
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::path();
        fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
        let text = toml::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = path.with_extension("toml.tmp");
        fs::write(&tmp, text).map_err(|e| format!("No se pudo guardar la configuración: {e}"))?;
        fs::rename(&tmp, &path).map_err(|e| format!("No se pudo guardar la configuración: {e}"))
    }
}
