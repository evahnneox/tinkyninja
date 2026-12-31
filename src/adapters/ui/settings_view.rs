use eframe::egui::{self, Align, Button, Label, Layout, RichText};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, TryRecvError};

use super::theme::{self, L, M, XS};
use crate::application::ports::{FolderPicker, GlobalHotkeys};
use crate::domain::hotkeys::Action;
use crate::domain::settings::Settings;

#[derive(Default)]
pub struct State {
    /// Atajo que está esperando su nueva combinación.
    capture: Option<Action>,
    /// Por qué no vale la última combinación probada.
    problem: Option<String>,
    picking: Option<Receiver<PathBuf>>,
    confirm_reset: bool,
}

impl State {
    pub fn capturing(&self) -> bool {
        self.capture.is_some()
    }

    pub fn cancel_capture(&mut self) {
        self.capture = None;
        self.problem = None;
    }
}

/// Edita los ajustes directamente: cada cambio se aplica al momento.
pub fn show(
    ui: &mut egui::Ui,
    s: &mut Settings,
    st: &mut State,
    hotkeys: &dyn GlobalHotkeys,
    folders: &dyn FolderPicker,
    idle: bool,
) {
    let muted = theme::muted(ui);

    ui.heading("Atajos de teclado");
    ui.colored_label(muted, "Haz clic en uno y pulsa las teclas que quieras.");
    capture_hotkey(ui, s, st, hotkeys);
    for a in Action::ALL {
        let waiting = st.capture == Some(a);
        setting(ui, a.label(), |ui| {
            let text = if waiting { "Pulsa las teclas…".to_string() } else { s.hotkeys.get_mut(a).label() };
            // Al cambiar un atajo se sueltan todos: nunca con algo en marcha, que quedaría sin parada de emergencia.
            let button = ui.add_enabled(idle, Button::new(text).selected(waiting).corner_radius(theme::RADIUS).min_size(egui::vec2(88.0, L)));
            if button.on_disabled_hover_text("Detén lo que está en marcha para cambiarlo").clicked() {
                st.cancel_capture();
                st.capture = (!waiting).then_some(a);
            }
        });
        if waiting {
            ui.label(st.problem.as_deref().unwrap_or("Puedes añadir Ctrl, Alt o Mayús. Esc para cancelar."));
        }
    }

    ui.add_space(M);
    ui.heading("Ventana");
    // De derecha a izquierda: la última opción se añade primero.
    setting(ui, "Tema", |ui| {
        ui.selectable_value(&mut s.dark_theme, false, "Claro");
        ui.selectable_value(&mut s.dark_theme, true, "Oscuro");
    });
    setting(ui, "Al abrir la app", |ui| {
        ui.selectable_value(&mut s.start_minimized, true, "Empezar minimizada");
        ui.selectable_value(&mut s.start_minimized, false, "Mostrar la ventana");
    });
    setting(ui, "Al pulsar la X", |ui| {
        ui.selectable_value(&mut s.close_to_minimize, true, "Minimizar");
        ui.selectable_value(&mut s.close_to_minimize, false, "Cerrar la app");
    });

    ui.add_space(M);
    ui.heading("Carpeta de las macros");
    match st.picking.as_ref().map(|rx| rx.try_recv()) {
        Some(Ok(dir)) => {
            s.storage_dir = dir;
            st.picking = None;
        }
        Some(Err(TryRecvError::Disconnected)) => st.picking = None, // se cerró sin elegir
        _ => {}
    }
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.add_enabled(st.picking.is_none(), Button::new("Cambiar carpeta")).clicked() {
                let (tx, rx) = mpsc::channel();
                let ctx = ui.ctx().clone();
                st.picking = Some(rx);
                folders.pick(
                    &s.storage_dir,
                    Box::new(move |dir| {
                        let _ = tx.send(dir);
                        ctx.request_repaint();
                    }),
                );
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add(Label::new(RichText::new(s.storage_dir.display().to_string()).color(muted)).truncate());
            });
        });
    });

    ui.add_space(M);
    ui.heading("Autoclicker");
    setting(ui, "Intervalo más corto permitido", |ui| {
        ui.add(egui::DragValue::new(&mut s.min_interval_ms).range(1..=60_000).suffix(" ms"));
    });
    ui.colored_label(muted, "Súbelo si quieres evitar ir demasiado rápido por error.");

    ui.add_space(M);
    ui.horizontal(|ui| {
        if !st.confirm_reset {
            st.confirm_reset = ui.add_enabled(idle, Button::new("Restablecer ajustes")).clicked();
            return;
        }
        ui.label("¿Volver a los ajustes iniciales?");
        if ui.button("Cancelar").clicked() {
            st.confirm_reset = false;
        }
        if ui.add_enabled(idle, Button::new("Sí, restablecer")).clicked() {
            st.confirm_reset = false;
            st.cancel_capture();
            // La carpeta y lo que se elige en las otras pestañas no se tocan.
            *s = Settings {
                storage_dir: s.storage_dir.clone(),
                clicker: s.clicker.clone(),
                playback: s.playback,
                ..Settings::default()
            };
        }
    });
}

fn capture_hotkey(ui: &egui::Ui, s: &mut Settings, st: &mut State, hotkeys: &dyn GlobalHotkeys) {
    let Some(a) = st.capture else {
        return;
    };
    // Sin el foco, lo que se teclea va dirigido a otra app.
    if ui.input(|i| i.key_pressed(egui::Key::Escape) || !i.focused) {
        st.cancel_capture();
        return;
    }
    let Some(h) = hotkeys.pressed() else {
        return;
    };
    if h.blocks_typing() {
        st.problem = Some(format!("Con {} no podrías escribir esa tecla. Añade Ctrl o Alt.", h.label()));
    } else if let Some(other) = s.hotkeys.owner(h).filter(|o| *o != a) {
        st.problem = Some(format!("{} ya se usa para «{}». Prueba otra.", h.label(), other.label()));
    } else {
        *s.hotkeys.get_mut(a) = h;
        st.cancel_capture();
    }
}

/// Nombre a la izquierda y control a la derecha.
fn setting(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = XS;
            add(ui);
        });
    });
}
