use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::domain::clicker::ClickerConfig;
use crate::domain::hotkeys::{Action, Hotkey};
use crate::domain::playback::PlaybackOptions;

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
            emergency: Hotkey::key(0x13),       // Pausa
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

    /// Acción que ya usa esa combinación.
    pub fn owner(&self, h: Hotkey) -> Option<Action> {
        self.bindings().into_iter().find(|(_, other)| *other == h).map(|(a, _)| a)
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
    /// Vacía hasta que el almacenamiento le pone su carpeta por defecto.
    pub storage_dir: PathBuf,
    /// Seguridad: intervalo mínimo que acepta el autoclicker.
    pub min_interval_ms: u64,
    pub hotkeys: Hotkeys,
    pub clicker: ClickerConfig,
    pub playback: PlaybackOptions,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            start_minimized: false,
            dark_theme: true,
            close_to_minimize: false,
            storage_dir: PathBuf::new(),
            min_interval_ms: 1,
            hotkeys: Hotkeys::default(),
            clicker: ClickerConfig::default(),
            playback: PlaybackOptions::default(),
        }
    }
}
