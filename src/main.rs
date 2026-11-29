#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tinkyninja::config::settings::Settings;
use tinkyninja::ui::MainWindow;

fn main() -> eframe::Result {
    let (settings, warning) = Settings::load();
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("TinkyNinja")
            .with_inner_size([460.0, 560.0])
            .with_min_inner_size([400.0, 420.0])
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).expect("icono no válido"),
            ),
        ..Default::default()
    };
    eframe::run_native(
        "TinkyNinja",
        options,
        Box::new(move |cc| Ok(Box::new(MainWindow::new(cc, settings, warning)))),
    )
}
