#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Arc;

use tinkyninja::adapters::storage::macros::JsonMacros;
use tinkyninja::adapters::storage::settings::TomlSettings;
use tinkyninja::adapters::ui::MainWindow;
use tinkyninja::adapters::windows::{WindowsFolderPicker, WindowsInput};
use tinkyninja::application::core::Core;
use tinkyninja::application::ports::{Ports, SettingsRepository};

fn main() -> eframe::Result {
    let store = TomlSettings::new();
    let (settings, warning) = store.load();
    let ports = Ports {
        input: Arc::new(WindowsInput),
        recorder: Box::new(WindowsInput),
        macros: Box::new(JsonMacros),
        settings: Box::new(store),
    };
    let mut core = Core::new(settings, ports);
    if let Some(w) = warning {
        core.message = w;
    }
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("TinkyNinja")
            .with_inner_size([480.0, 640.0])
            .with_min_inner_size([440.0, 480.0])
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).expect("icono no válido"),
            ),
        ..Default::default()
    };
    eframe::run_native(
        "TinkyNinja",
        options,
        Box::new(move |cc| Ok(Box::new(MainWindow::new(cc, core, Box::new(WindowsInput), Box::new(WindowsFolderPicker))))),
    )
}
