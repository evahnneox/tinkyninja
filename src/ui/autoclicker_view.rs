use eframe::egui;
use std::time::{Duration, Instant};

use crate::app::{Activity, Core, Status};
use crate::autoclicker::config::{ClickType, Position, RunMode, PRESETS_MS};
use crate::input::mouse::{self, MouseButton};
use crate::utils::format_duration;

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

    ui.horizontal(|ui| {
        if ui.add_enabled(idle, egui::Button::new("▶ Iniciar")).clicked() {
            core.start_clicker();
        }
        if ui.add_enabled(running, egui::Button::new("⏹ Detener")).clicked() {
            core.stop_all();
        }
        ui.label(format!("Clics: {}", status.clicks));
        if running {
            ui.label(format_duration(status.elapsed));
        }
    });
    ui.separator();

    let cfg = &mut core.settings.clicker;
    ui.add_enabled_ui(idle, |ui| {
        ui.horizontal(|ui| {
            ui.label("Botón:");
            for b in [MouseButton::Left, MouseButton::Right, MouseButton::Middle] {
                ui.radio_value(&mut cfg.button, b, b.label());
            }
        });

        ui.label("Intervalo:");
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut cfg.hours).range(0..=999).suffix(" h"));
            ui.add(egui::DragValue::new(&mut cfg.minutes).range(0..=59).suffix(" min"));
            ui.add(egui::DragValue::new(&mut cfg.seconds).range(0..=59).suffix(" s"));
            ui.add(egui::DragValue::new(&mut cfg.millis).range(0..=999).suffix(" ms"));
        });
        ui.horizontal(|ui| {
            ui.label("o clics por segundo:");
            let mut cps = 1000.0 / cfg.interval().as_millis().max(1) as f64;
            let field = egui::DragValue::new(&mut cps).range(0.01..=1000.0).speed(0.1).max_decimals(2);
            if ui.add(field).changed() {
                // shortcut: el intervalo va en ms enteros, así que p. ej. 3 clics/s queda en 333 ms (3,003 clics/s)
                cfg.set_interval_ms((1000.0 / cps).round().max(1.0) as u64);
            }
        });
        ui.horizontal_wrapped(|ui| {
            for ms in PRESETS_MS {
                let label = if ms >= 1000 { "1 s".to_string() } else { format!("{ms} ms") };
                if ui.small_button(label).clicked() {
                    cfg.set_interval_ms(ms);
                }
            }
        });

        ui.label("Modo:");
        ui.horizontal(|ui| {
            if ui.radio(cfg.mode == RunMode::Infinite, "Infinito").clicked() {
                cfg.mode = RunMode::Infinite;
            }
            if ui.radio(matches!(cfg.mode, RunMode::Count(_)), "Cantidad").clicked() && !matches!(cfg.mode, RunMode::Count(_)) {
                cfg.mode = RunMode::Count(100);
            }
            if ui.radio(matches!(cfg.mode, RunMode::Duration(_)), "Durante").clicked()
                && !matches!(cfg.mode, RunMode::Duration(_))
            {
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

        ui.label("Posición:");
        ui.horizontal(|ui| {
            if ui.radio(cfg.position == Position::Current, "Actual").clicked() {
                cfg.position = Position::Current;
            }
            if ui.radio(matches!(cfg.position, Position::Fixed { .. }), "Fija").clicked()
                && cfg.position == Position::Current
            {
                let (x, y) = mouse::cursor_pos();
                cfg.position = Position::Fixed { x, y };
            }
        });
        if let Position::Fixed { x, y } = &mut cfg.position {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(x).prefix("X: "));
                ui.add(egui::DragValue::new(y).prefix("Y: "));
                match st.capture_at {
                    Some(t) if t.elapsed() >= CAPTURE_DELAY => {
                        (*x, *y) = mouse::cursor_pos();
                        st.capture_at = None;
                    }
                    Some(t) => {
                        let left = CAPTURE_DELAY.saturating_sub(t.elapsed()).as_secs() + 1;
                        ui.label(format!("Coloca el cursor… {left}"));
                    }
                    None => {
                        if ui.button("Capturar posición (3 s)").clicked() {
                            st.capture_at = Some(Instant::now());
                        }
                    }
                }
            });
        }

        ui.label("Tipo de clic:");
        ui.horizontal(|ui| {
            ui.radio_value(&mut cfg.click, ClickType::Single, "Normal");
            ui.radio_value(&mut cfg.click, ClickType::Double, "Doble");
            if ui.radio(matches!(cfg.click, ClickType::Hold(_)), "Mantener").clicked()
                && !matches!(cfg.click, ClickType::Hold(_))
            {
                cfg.click = ClickType::Hold(50);
            }
            if let ClickType::Hold(ms) = &mut cfg.click {
                ui.add(egui::DragValue::new(ms).range(1..=3_600_000).suffix(" ms"));
            }
        });
    });
}
