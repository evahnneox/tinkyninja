use eframe::egui;
use std::path::PathBuf;
use std::time::Duration;

use super::theme::{self, M, S, XS};
use super::widgets::{deck, row, Icon, Key};
use super::format_duration;
use crate::application::core::{Activity, Core, Status};
use crate::application::ports::Entry;
use crate::domain::playback::Repeat;

pub struct State {
    pub library: Vec<Entry>,
    save_name: String,
    renaming: Option<(PathBuf, String)>,
    confirm_delete: Option<PathBuf>,
}

impl State {
    pub fn new(library: Vec<Entry>) -> Self {
        State { library, save_name: String::new(), renaming: None, confirm_delete: None }
    }
}

pub fn show(ui: &mut egui::Ui, core: &mut Core, status: &Status, st: &mut State) {
    let idle = status.activity == Activity::Idle;
    let playing = matches!(status.activity, Activity::Playing | Activity::Paused);
    let paused = status.activity == Activity::Paused;

    let keys = &core.settings.hotkeys;
    let pressed = deck(
        ui,
        [
            Key { icon: Icon::Record, label: "Grabar", hotkey: keys.start_recording.label(), enabled: idle, primary: true },
            Key { icon: Icon::Stop, label: "Detener", hotkey: keys.stop.label(), enabled: !idle, primary: true },
            Key {
                icon: Icon::Play,
                label: "Reproducir",
                hotkey: keys.start.label(),
                enabled: idle && core.current.is_some(),
                primary: false,
            },
            Key {
                icon: if paused { Icon::Play } else { Icon::Pause },
                label: if paused { "Reanudar" } else { "Pausar" },
                hotkey: keys.toggle_pause.label(),
                enabled: playing,
                primary: false,
            },
        ],
    );
    match pressed {
        Some(0) => core.start_recording(),
        Some(1) => core.stop_all(),
        Some(2) => core.play(),
        Some(3) => core.toggle_pause(),
        _ => {}
    }

    ui.add_space(S);
    let muted = theme::muted(ui);
    if status.activity == Activity::Recording {
        ui.heading("Grabando lo que haces");
        ui.colored_label(muted, "Se guardan el ratón, la rueda y el teclado hasta que pulses Detener.");
    } else if let Some(m) = core.current.clone() {
        ui.add(egui::Label::new(egui::RichText::new(&m.name).heading()).truncate());
        let detail = match core.settings.playback.repeat {
            Repeat::Times(n) if playing => format!("Repetición {} de {n}", (status.reps + 1).min(n)),
            Repeat::Infinite if playing => format!("Repetición {}, sin fin", status.reps + 1),
            _ => summary(m.duration_ms, m.events.len()),
        };
        ui.colored_label(muted, detail);
        ui.horizontal(|ui| {
            let can_save = !st.save_name.trim().is_empty();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let save = ui.add_enabled(can_save, egui::Button::new("Guardar")).clicked();
                ui.add(name_field(&mut st.save_name).hint_text("Nombre para guardarla").desired_width(f32::INFINITY));
                if save && core.save_macro(&st.save_name) {
                    st.save_name.clear();
                    st.library = core.library();
                }
            });
        });
    } else {
        ui.heading("Graba tu primera macro");
        ui.colored_label(muted, "Pulsa Grabar, haz lo que quieras repetir y pulsa Detener.");
    }

    ui.add_space(S);
    ui.add_enabled_ui(idle, |ui| {
        let opts = &mut core.settings.playback;
        row(ui, "Repetir", |ui| {
            let mut times = match opts.repeat {
                Repeat::Times(n) => n,
                Repeat::Infinite => 1,
            };
            let mut infinite = opts.repeat == Repeat::Infinite;
            let suffix = if times == 1 { " vez" } else { " veces" };
            ui.add_enabled(!infinite, egui::DragValue::new(&mut times).range(1..=1_000_000).suffix(suffix));
            ui.toggle_value(&mut infinite, "Sin fin");
            opts.repeat = if infinite { Repeat::Infinite } else { Repeat::Times(times.max(1)) };
        });
        row(ui, "Velocidad", |ui| {
            ui.add(egui::Slider::new(&mut opts.speed, 0.25..=4.0).suffix("x").logarithmic(true));
            if ui.button("Normal").clicked() {
                opts.speed = 1.0;
            }
        });
    });

    ui.add_space(M);
    ui.horizontal(|ui| {
        ui.heading("Guardadas");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if quiet(ui, "Actualizar") {
                st.library = core.library();
            }
        });
    });
    if st.library.is_empty() {
        ui.colored_label(muted, format!("Las macros que guardes aparecerán aquí. Carpeta: {}", core.settings.storage_dir.display()));
    }

    let mut changed = false;
    for e in &st.library {
        ui.horizontal(|ui| {
            // Primero los botones, a la derecha; el nombre ocupa lo que quede.
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if let Some((path, name)) = st.renaming.as_mut().filter(|(path, _)| *path == e.path) {
                    let cancel = ui.button("Cancelar").clicked();
                    let accept = ui.add_enabled(!name.trim().is_empty(), egui::Button::new("Renombrar")).clicked();
                    ui.add(name_field(name).desired_width(f32::INFINITY));
                    if accept {
                        core.rename_macro(path, name);
                        changed = true;
                    }
                    if accept || cancel {
                        st.renaming = None;
                    }
                    return;
                }
                if st.confirm_delete.as_ref() == Some(&e.path) {
                    let cancel = ui.button("Cancelar").clicked();
                    let accept = ui.button("Sí, eliminar").clicked();
                    if accept {
                        core.delete_macro(e);
                        changed = true;
                    }
                    if accept || cancel {
                        st.confirm_delete = None;
                    }
                } else {
                    if quiet(ui, "Eliminar") {
                        st.confirm_delete = Some(e.path.clone());
                    }
                    if quiet(ui, "Renombrar") {
                        st.renaming = Some((e.path.clone(), e.name.clone()));
                    }
                    if ui.add_enabled(idle, egui::Button::new("Cargar")).clicked() {
                        core.load_macro(&e.path);
                    }
                }
                ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.add(egui::Label::new(&e.name).truncate());
                    ui.add(egui::Label::new(egui::RichText::new(summary(e.duration_ms, e.events)).small().color(muted)).truncate());
                });
            });
        });
    }
    if changed {
        st.library = core.library();
    }
}

/// Botón secundario: solo muestra su fondo al pasar por encima o enfocarlo.
fn quiet(ui: &mut egui::Ui, text: &str) -> bool {
    ui.selectable_label(false, text).clicked()
}

fn name_field(text: &mut String) -> egui::TextEdit<'_> {
    egui::TextEdit::singleline(text).margin(egui::vec2(S, XS))
}

fn summary(duration_ms: u64, events: usize) -> String {
    let events = if events == 1 { "1 evento".to_string() } else { format!("{events} eventos") };
    format!("{}, {events}", format_duration(Duration::from_millis(duration_ms)))
}
