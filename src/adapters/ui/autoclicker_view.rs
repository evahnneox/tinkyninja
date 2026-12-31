use eframe::egui;
use std::time::{Duration, Instant};

use super::format_duration;
use super::theme::S;
use super::widgets::{deck, row, Icon, Key};
use crate::application::core::{Activity, Core, Status};
use crate::domain::clicker::{ClickType, Position, RunMode, PRESETS_MS};
use crate::domain::input::MouseButton;

const CAPTURE_DELAY: Duration = Duration::from_secs(3);

#[derive(Default)]
pub struct State {
    capture_at: Option<Instant>,
}

impl State {
    pub fn capturing(&self) -> bool {
        self.capture_at.is_some()
    }
}

pub fn show(ui: &mut egui::Ui, core: &mut Core, status: &Status, st: &mut State) {
    let running = status.activity == Activity::Clicking;
    let idle = status.activity == Activity::Idle;

    let hotkey = core.settings.hotkeys.toggle_clicker.label();
    let pressed = deck(
        ui,
        [
            Key { icon: Icon::Play, label: "Iniciar", hotkey: hotkey.clone(), enabled: idle, primary: true },
            Key { icon: Icon::Stop, label: "Detener", hotkey, enabled: running, primary: true },
        ],
    );
    match pressed {
        Some(0) => core.start_clicker(),
        Some(1) => core.stop_all(),
        _ => {}
    }
    ui.add_space(S);

    let cursor = core.cursor_pos();
    let cfg = &mut core.settings.clicker;
    ui.add_enabled_ui(idle, |ui| {
        row(ui, "Botón", |ui| {
            for b in [MouseButton::Left, MouseButton::Right, MouseButton::Middle] {
                ui.selectable_value(&mut cfg.button, b, b.label());
            }
        });
        row(ui, "Tipo de clic", |ui| {
            ui.selectable_value(&mut cfg.click, ClickType::Single, "Normal");
            ui.selectable_value(&mut cfg.click, ClickType::Double, "Doble");
            let hold = matches!(cfg.click, ClickType::Hold(_));
            if ui.selectable_label(hold, "Mantener").clicked() && !hold {
                cfg.click = ClickType::Hold(50);
            }
            if let ClickType::Hold(ms) = &mut cfg.click {
                ui.add(egui::DragValue::new(ms).range(1..=3_600_000).suffix(" ms"));
            }
        });

        ui.add_space(S);
        row(ui, "Un clic cada", |ui| {
            ui.add(egui::DragValue::new(&mut cfg.hours).range(0..=999).suffix(" h"));
            ui.add(egui::DragValue::new(&mut cfg.minutes).range(0..=59).suffix(" min"));
            ui.add(egui::DragValue::new(&mut cfg.seconds).range(0..=59).suffix(" s"));
            ui.add(egui::DragValue::new(&mut cfg.millis).range(0..=999).suffix(" ms"));
        });
        row(ui, "", |ui| {
            // Más juntos, para que quepan en una línea.
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.spacing_mut().button_padding.x = 6.0;
            for ms in PRESETS_MS {
                let label = if ms >= 1000 { "1 s".to_string() } else { format!("{ms} ms") };
                if ui.selectable_label(cfg.interval() == Duration::from_millis(ms), label).clicked() {
                    cfg.set_interval_ms(ms);
                }
            }
        });
        row(ui, "", |ui| {
            let mut cps = 1000.0 / cfg.interval().as_millis().max(1) as f64;
            let field = egui::DragValue::new(&mut cps).range(0.01..=1000.0).speed(0.1).max_decimals(2);
            if ui.add(field).changed() {
                // shortcut: el intervalo va en ms enteros, así que p. ej. 3 clics/s queda en 333 ms (3,003 clics/s)
                cfg.set_interval_ms((1000.0 / cps).round().max(1.0) as u64);
            }
            ui.label("clics por segundo");
        });

        ui.add_space(S);
        row(ui, "Parar", |ui| {
            ui.selectable_value(&mut cfg.mode, RunMode::Infinite, "A mano");
            let count = matches!(cfg.mode, RunMode::Count(_));
            if ui.selectable_label(count, "Tras unos clics").clicked() && !count {
                cfg.mode = RunMode::Count(100);
            }
            let timed = matches!(cfg.mode, RunMode::Duration(_));
            if ui.selectable_label(timed, "Tras un tiempo").clicked() && !timed {
                cfg.mode = RunMode::Duration(60);
            }
            match &mut cfg.mode {
                RunMode::Count(n) => {
                    ui.add(egui::DragValue::new(n).range(1..=u64::MAX).suffix(" clics"));
                }
                RunMode::Duration(s) => {
                    ui.add(egui::DragValue::new(s).range(1..=u64::MAX).suffix(" s"));
                }
                RunMode::Infinite => {}
            }
        });
        row(ui, "Dónde", |ui| {
            ui.selectable_value(&mut cfg.position, Position::Current, "Donde esté el cursor");
            let fixed = matches!(cfg.position, Position::Fixed { .. });
            if ui.selectable_label(fixed, "En un punto fijo").clicked() && !fixed {
                let (x, y) = cursor;
                cfg.position = Position::Fixed { x, y };
            }
        });
        if let Position::Fixed { x, y } = &mut cfg.position {
            row(ui, "", |ui| {
                ui.add(egui::DragValue::new(x).prefix("X "));
                ui.add(egui::DragValue::new(y).prefix("Y "));
                match st.capture_at {
                    Some(t) if t.elapsed() >= CAPTURE_DELAY => {
                        (*x, *y) = cursor;
                        st.capture_at = None;
                    }
                    Some(t) => {
                        let left = CAPTURE_DELAY.saturating_sub(t.elapsed()).as_secs() + 1;
                        ui.label(format!("Lleva el cursor al punto: {left}"));
                    }
                    None => {
                        if ui.button("Capturar en 3 segundos").clicked() {
                            st.capture_at = Some(Instant::now());
                        }
                    }
                }
            });
        }
    });
    if running {
        ui.label(format!("En marcha desde hace {}", format_duration(status.elapsed)));
    }
}
