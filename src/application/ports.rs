//! Puertos: lo que la aplicación necesita del exterior. Los implementa `adapters`.

use std::any::Any;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::domain::hotkeys::{Action, Hotkey};
use crate::domain::input::MouseButton;
use crate::domain::macros::{Event, Macro};
use crate::domain::settings::Settings;

/// Genera entradas de ratón y teclado.
pub trait InputDevice: Send + Sync {
    fn move_to(&self, x: i32, y: i32);
    fn button(&self, b: MouseButton, down: bool);
    fn click(&self, b: MouseButton);
    /// `delta` positivo sube y negativo baja; una muesca de la rueda son 120.
    fn scroll(&self, delta: i32);
    fn key(&self, vk: u16, scan: u16, extended: bool, down: bool);
    fn cursor_pos(&self) -> (i32, i32);
    /// Esperas con precisión de 1 ms mientras viva el valor devuelto.
    fn precise_timing(&self) -> Box<dyn Any>;
}

/// Captura lo que hace el usuario, solo entre `start` y `stop`.
pub trait InputRecorder: Send {
    /// `hotkeys`: combinaciones que no se graban, como la que detiene la grabación.
    fn start(&self, hotkeys: Vec<Hotkey>) -> Result<Box<dyn RecordingSession>, String>;
}

pub trait RecordingSession: Send {
    fn stop(self: Box<Self>) -> Vec<Event>;
}

/// Datos de una macro guardada, para mostrarla en la biblioteca.
pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub duration_ms: u64,
    pub events: usize,
}

pub trait MacroRepository: Send {
    /// Guarda sin sobrescribir: si ya hay una macro con ese nombre, devuelve error.
    fn save(&self, dir: &Path, m: &Macro) -> Result<PathBuf, String>;
    fn load(&self, path: &Path) -> Result<Macro, String>;
    fn rename(&self, path: &Path, new_name: &str) -> Result<PathBuf, String>;
    fn delete(&self, path: &Path) -> Result<(), String>;
    fn list(&self, dir: &Path) -> Vec<Entry>;
}

pub trait SettingsRepository: Send {
    /// Devuelve la configuración y un aviso si existía pero no se pudo leer.
    fn load(&self) -> (Settings, Option<String>);
    fn save(&self, s: &Settings) -> Result<(), String>;
}

pub trait GlobalHotkeys {
    /// Las hotkeys siguen activas mientras viva el primer valor devuelto. El segundo son las
    /// acciones cuya combinación ya está ocupada por otra app o repetida.
    fn register(
        &self,
        bindings: Vec<(Action, Hotkey)>,
        on_action: Box<dyn Fn(Action) + Send>,
    ) -> (Box<dyn Any>, Vec<Action>);
    /// Combinación que se está pulsando ahora, si puede servir de atajo.
    fn pressed(&self) -> Option<Hotkey>;
}

pub trait FolderPicker {
    /// Pide una carpeta al usuario sin bloquear; `done` solo se llama si elige una.
    fn pick(&self, current: &Path, done: Box<dyn FnOnce(PathBuf) + Send>);
}

/// Adaptadores que usa `Core`.
pub struct Ports {
    pub input: Arc<dyn InputDevice>,
    pub recorder: Box<dyn InputRecorder>,
    pub macros: Box<dyn MacroRepository>,
    pub settings: Box<dyn SettingsRepository>,
}
