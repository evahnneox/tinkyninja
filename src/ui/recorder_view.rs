use eframe::egui;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use crate::app::{Activity, Core, Status};
use crate::recorder::playback::Repeat;
use crate::recorder::serialization::{self, Entry};
use crate::utils::format_duration;

pub struct State {
    library: Vec<Entry>,
    save_name: String,
    renaming: Option<(PathBuf, String)>,
    confirm_delete: Option<PathBuf>,
}

impl State {
    pub fn new(dir: &Path) -> Self {
        State { library: serialization::list(dir), save_name: String::new(), renaming: None, confirm_delete: None }
    }

    pub fn refresh(&mut self, dir: &Path) {
        self.library = serialization::list(dir);
    }
}

pub fn show(ui: &mut egui::Ui, core: &mut Core, status: &Status, st: &mut State) {
    let idle = status.activity == Activity::Idle;
    let playing = matches!(status.activity, Activity::Playing | Activity::Paused);

    ui.horizontal(|ui| {
        if ui.add_enabled(idle, egui::Button::new("⏺ Grabar")).clicked() {
            core.start_recording();
        }
        if ui.add_enabled(!idle, egui::Button::new("⏹ Detener")).clicked() {
            core.stop_all();
        }
        if ui.add_enabled(idle && core.current.is_some(), egui::Button::new("▶ Reproducir")).clicked() {
            core.play();
        }
        let pause_label = if status.activity == Activity::Paused { "⏵ Reanudar" } else { "⏸ Pausar" };
        if ui.add_enabled(playing, egui::Button::new(pause_label)).clicked() {
            core.toggle_pause();
        }
    });

    match status.activity {
        Activity::Recording => {
            ui.colored_label(egui::Color32::from_rgb(220, 50, 50), format!("● Grabando — {}", format_duration(status.elapsed)));
        }
        Activity::Playing | Activity::Paused => {
            ui.label(format!("Repeticiones completadas: {} — {}", status.reps, format_duration(status.elapsed)));
        }
        _ => {}
    }

    ui.separator();
    match &core.current {
        Some(m) => ui.label(format!(
            "Macro actual: {} — {} — {} eventos",
            m.name,
            format_duration(Duration::from_millis(m.duration_ms)),
            m.events.len()
        )),
        None => ui.weak("Sin macro: graba una o carga una de la biblioteca."),
    };

    ui.add_enabled_ui(idle, |ui| {
        let opts = &mut core.settings.playback;
        ui.horizontal(|ui| {
            ui.label("Repeticiones:");
            let mut times = match opts.repeat {
                Repeat::Times(n) => n,
                Repeat::Infinite => 0,
            };
            let mut infinite = opts.repeat == Repeat::Infinite;
            ui.checkbox(&mut infinite, "Infinito (bucle)");
            if !infinite {
                ui.add(egui::DragValue::new(&mut times).range(1..=1_000_000).suffix(" veces"));
            }
            opts.repeat = if infinite { Repeat::Infinite } else { Repeat::Times(times.max(1)) };
        });
        ui.horizontal(|ui| {
            ui.label("Velocidad:");
            ui.add(egui::Slider::new(&mut opts.speed, 0.25..=4.0).suffix("x").logarithmic(true));
            if ui.small_button("1x").clicked() {
                opts.speed = 1.0;
            }
        });
    });

    ui.separator();
    ui.horizontal(|ui| {
        ui.label("Guardar como:");
        ui.text_edit_singleline(&mut st.save_name);
        let can_save = core.current.is_some() && !st.save_name.trim().is_empty();
        if ui.add_enabled(can_save, egui::Button::new("💾 Guardar")).clicked() {
            if let Some(m) = &core.current {
                let mut m = (**m).clone();
                m.name = st.save_name.trim().to_string();
                match serialization::save(&core.settings.storage_dir, &m) {
                    Ok(_) => {
                        core.message = format!("Guardada \"{}\"", m.name);
                        core.current = Some(Arc::new(m));
                        st.save_name.clear();
                        st.refresh(&core.settings.storage_dir);
                    }
                    Err(e) => core.message = e,
                }
            }
        }
    });

    ui.horizontal(|ui| {
        ui.strong("Biblioteca");
        if ui.small_button("⟳ Actualizar").clicked() {
            st.refresh(&core.settings.storage_dir);
        }
    });
    if st.library.is_empty() {
        ui.weak(format!("No hay macros en {}", core.settings.storage_dir.display()));
    }

    let mut changed = false;
    for e in &st.library {
        ui.horizontal(|ui| {
            if let Some((path, name)) = &mut st.renaming {
                if *path == e.path {
                    ui.text_edit_singleline(name);
                    if ui.button("Aceptar").clicked() && !name.trim().is_empty() {
                        core.message = match serialization::rename(path, name) {
                            Ok(_) => "Macro renombrada".into(),
                            Err(err) => err,
                        };
                        st.renaming = None;
                        changed = true;
                    } else if ui.button("Cancelar").clicked() {
                        st.renaming = None;
                    }
                    return;
                }
            }
            ui.label(format!(
                "{} — {} — {} eventos",
                e.name,
                format_duration(Duration::from_millis(e.duration_ms)),
                e.events
            ));
            if ui.add_enabled(idle, egui::Button::new("Cargar")).clicked() {
                match serialization::load(&e.path) {
                    Ok(m) => {
                        core.message = format!("Cargada \"{}\"", m.name);
                        core.current = Some(Arc::new(m));
                    }
                    Err(err) => core.message = err,
                }
            }
            if ui.button("Renombrar").clicked() {
                st.renaming = Some((e.path.clone(), e.name.clone()));
            }
            if st.confirm_delete.as_ref() == Some(&e.path) {
                if ui.button("¿Seguro? Eliminar").clicked() {
                    core.message = match serialization::delete(&e.path) {
                        Ok(()) => format!("Eliminada \"{}\"", e.name),
                        Err(err) => err,
                    };
                    st.confirm_delete = None;
                    changed = true;
                }
            } else if ui.button("Eliminar").clicked() {
                st.confirm_delete = Some(e.path.clone());
            }
        });
    }
    if changed {
        st.refresh(&core.settings.storage_dir);
    }
}
