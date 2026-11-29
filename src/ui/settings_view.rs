use eframe::egui;
use std::path::PathBuf;

use crate::config::settings::Settings;
use crate::input::hotkeys::{key_name, key_options, Action};

/// Edita un borrador de la configuración. Devuelve `true` al pulsar Guardar.
pub fn show(ui: &mut egui::Ui, draft: &mut Settings) -> bool {
    ui.strong("Hotkeys globales");
    egui::Grid::new("hotkeys").num_columns(5).striped(true).show(ui, |ui| {
        for a in Action::ALL {
            let h = draft.hotkeys.get_mut(a);
            ui.label(a.label());
            ui.checkbox(&mut h.ctrl, "Ctrl");
            ui.checkbox(&mut h.alt, "Alt");
            ui.checkbox(&mut h.shift, "Mayús");
            egui::ComboBox::from_id_salt(a.label()).selected_text(key_name(h.key)).show_ui(ui, |ui| {
                for vk in key_options() {
                    ui.selectable_value(&mut h.key, vk, key_name(vk));
                }
            });
            ui.end_row();
        }
    });

    ui.separator();
    ui.strong("General");
    ui.checkbox(&mut draft.start_minimized, "Iniciar minimizado");
    ui.horizontal(|ui| {
        ui.label("Tema:");
        ui.radio_value(&mut draft.dark_theme, true, "Oscuro");
        ui.radio_value(&mut draft.dark_theme, false, "Claro");
    });
    ui.horizontal(|ui| {
        ui.label("Al cerrar la ventana:");
        ui.radio_value(&mut draft.close_to_minimize, false, "Salir");
        ui.radio_value(&mut draft.close_to_minimize, true, "Minimizar");
    });
    ui.horizontal(|ui| {
        ui.label("Carpeta de macros:");
        let mut dir = draft.storage_dir.display().to_string();
        if ui.text_edit_singleline(&mut dir).changed() {
            draft.storage_dir = PathBuf::from(dir);
        }
    });

    ui.separator();
    ui.strong("Seguridad");
    ui.horizontal(|ui| {
        ui.label("Intervalo mínimo del autoclicker:");
        ui.add(egui::DragValue::new(&mut draft.min_interval_ms).range(1..=60_000).suffix(" ms"));
    });
    ui.weak("La parada de emergencia (arriba) detiene cualquier automatización al instante.");

    ui.separator();
    ui.horizontal(|ui| {
        let save = ui.button("Guardar").clicked();
        if ui.button("Restablecer valores por defecto").clicked() {
            let storage = draft.storage_dir.clone();
            *draft = Settings { storage_dir: storage, ..Settings::default() };
        }
        save
    })
    .inner
}
