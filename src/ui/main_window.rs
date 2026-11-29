use eframe::egui;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::{autoclicker_view, recorder_view, settings_view};
use crate::app::{Activity, Core, Section};
use crate::config::settings::Settings;
use crate::input::hotkeys::{Action, HotkeyListener};

#[derive(PartialEq)]
enum Tab {
    Recorder,
    Clicker,
    Settings,
}

pub struct MainWindow {
    core: Arc<Mutex<Core>>,
    hotkeys: Option<HotkeyListener>,
    hotkey_warning: Option<String>,
    tab: Tab,
    recorder: recorder_view::State,
    clicker: autoclicker_view::State,
    draft: Settings,
}

impl MainWindow {
    pub fn new(cc: &eframe::CreationContext, settings: Settings, warning: Option<String>) -> Self {
        apply_theme(&cc.egui_ctx, settings.dark_theme);
        if settings.start_minimized {
            cc.egui_ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        let mut core = Core::new(settings.clone());
        if let Some(w) = warning {
            core.message = w;
        }
        let mut win = MainWindow {
            core: Arc::new(Mutex::new(core)),
            hotkeys: None,
            hotkey_warning: None,
            tab: Tab::Recorder,
            recorder: recorder_view::State::new(&settings.storage_dir),
            clicker: Default::default(),
            draft: settings,
        };
        win.restart_hotkeys(&cc.egui_ctx);
        win
    }

    /// Se llama sin tener bloqueado `core`: el hilo de hotkeys podría estar esperándolo.
    fn restart_hotkeys(&mut self, ctx: &egui::Context) {
        self.hotkeys = None; // suelta las combinaciones anteriores antes de registrar las nuevas
        let bindings = self.core.lock().unwrap().settings.hotkeys.bindings();
        let (core, ctx2) = (self.core.clone(), ctx.clone());
        let (listener, failed) = HotkeyListener::start(bindings, move |a| {
            core.lock().unwrap().handle(a);
            ctx2.request_repaint();
        });
        self.hotkeys = Some(listener);
        self.hotkey_warning = (!failed.is_empty()).then(|| {
            let names: Vec<_> = failed.iter().map(|a| a.label()).collect();
            format!("Hotkeys ocupadas por otra app o repetidas: {}", names.join(", "))
        });
    }
}

fn apply_theme(ctx: &egui::Context, dark: bool) {
    ctx.set_visuals(if dark { egui::Visuals::dark() } else { egui::Visuals::light() });
}

fn activity_badge(a: Activity) -> (&'static str, egui::Color32) {
    match a {
        Activity::Idle => ("Inactivo", egui::Color32::GRAY),
        Activity::Clicking => ("Autoclicker", egui::Color32::from_rgb(60, 170, 90)),
        Activity::Recording => ("● Grabando", egui::Color32::from_rgb(220, 50, 50)),
        Activity::Playing => ("Reproduciendo", egui::Color32::from_rgb(60, 130, 220)),
        Activity::Paused => ("En pausa", egui::Color32::from_rgb(220, 160, 40)),
    }
}

impl eframe::App for MainWindow {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let close_to_minimize = self.core.lock().unwrap().settings.close_to_minimize;
        if ctx.input(|i| i.viewport().close_requested()) && close_to_minimize {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }

        let mut settings_saved = false;
        {
            let mut core = self.core.lock().unwrap();
            core.poll();
            match self.tab {
                Tab::Recorder => core.section = Section::Macro,
                Tab::Clicker => core.section = Section::Clicker,
                Tab::Settings => {}
            }
            let status = core.status();

            egui::TopBottomPanel::top("top").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("TinkyNinja");
                    let (label, color) = activity_badge(status.activity);
                    ui.colored_label(color, label);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.selectable_label(self.tab == Tab::Settings, "⚙ Configuración").clicked() {
                            self.tab = if self.tab == Tab::Settings { Tab::Recorder } else { Tab::Settings };
                            self.draft = core.settings.clone();
                        }
                    });
                });
                if self.tab != Tab::Settings {
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.tab, Tab::Recorder, "Macro Recorder");
                        ui.selectable_value(&mut self.tab, Tab::Clicker, "Autoclicker");
                    });
                }
            });

            egui::TopBottomPanel::bottom("bottom").show(ctx, |ui| {
                ui.label(&core.message);
                if let Some(w) = &self.hotkey_warning {
                    ui.colored_label(egui::Color32::from_rgb(220, 160, 40), w);
                }
                let h = &core.settings.hotkeys;
                ui.small(format!(
                    "{} iniciar · {} detener · {} grabar · {} clicker · {} pausa · {} emergencia",
                    h.start.label(),
                    h.stop.label(),
                    h.start_recording.label(),
                    h.toggle_clicker.label(),
                    h.toggle_pause.label(),
                    h.emergency.label()
                ));
            });

            egui::CentralPanel::default().show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| match self.tab {
                    Tab::Recorder => recorder_view::show(ui, &mut core, &status, &mut self.recorder),
                    Tab::Clicker => autoclicker_view::show(ui, &mut core, &status, &mut self.clicker),
                    Tab::Settings => {
                        if settings_view::show(ui, &mut self.draft) {
                            core.settings = self.draft.clone();
                            core.message = match core.settings.save() {
                                Ok(()) => "Configuración guardada".into(),
                                Err(e) => e,
                            };
                            self.recorder.refresh(&core.settings.storage_dir);
                            settings_saved = true;
                        }
                    }
                });
            });

            if !core.is_idle() || self.clicker.capturing() {
                ctx.request_repaint_after(Duration::from_millis(100));
            }
        }

        if settings_saved {
            apply_theme(ctx, self.draft.dark_theme);
            self.restart_hotkeys(ctx);
        }
    }
}

impl Drop for MainWindow {
    fn drop(&mut self) {
        // Primero las hotkeys, para que ninguna arranque nada mientras se detiene todo.
        self.hotkeys = None;
        self.core.lock().unwrap().handle(Action::Emergency);
    }
}
