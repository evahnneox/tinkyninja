use eframe::egui;
use std::any::Any;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::theme::{self, M, S};
use super::{autoclicker_view, band, recorder_view, settings_view};
use crate::application::core::{Core, Section};
use crate::application::ports::{FolderPicker, GlobalHotkeys};
use crate::domain::hotkeys::Action;

#[derive(PartialEq)]
enum Tab {
    Recorder,
    Clicker,
    Settings,
}

pub struct MainWindow {
    core: Arc<Mutex<Core>>,
    hotkeys: Box<dyn GlobalHotkeys>,
    /// Mantiene registradas las hotkeys mientras exista.
    active_hotkeys: Option<Box<dyn Any>>,
    hotkey_warning: Option<String>,
    tab: Tab,
    recorder: recorder_view::State,
    clicker: autoclicker_view::State,
    band: band::Cache,
    /// Se pulsó Salir: cerrar aunque la ventana esté configurada para minimizarse.
    quit: bool,
    folders: Box<dyn FolderPicker>,
    settings: settings_view::State,
    /// Hay ajustes cambiados sin escribir en disco.
    unsaved: bool,
}

impl MainWindow {
    pub fn new(cc: &eframe::CreationContext, core: Core, hotkeys: Box<dyn GlobalHotkeys>, folders: Box<dyn FolderPicker>) -> Self {
        theme::install(&cc.egui_ctx);
        theme::apply(&cc.egui_ctx, core.settings.dark_theme);
        if core.settings.start_minimized {
            cc.egui_ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        let recorder = recorder_view::State::new(core.library());
        let mut win = MainWindow {
            core: Arc::new(Mutex::new(core)),
            hotkeys,
            active_hotkeys: None,
            hotkey_warning: None,
            tab: Tab::Recorder,
            recorder,
            clicker: Default::default(),
            band: Default::default(),
            quit: false,
            folders,
            settings: Default::default(),
            unsaved: false,
        };
        win.restart_hotkeys(&cc.egui_ctx);
        win
    }

    /// Se llama sin tener bloqueado `core`: el hilo de hotkeys podría estar esperándolo.
    fn restart_hotkeys(&mut self, ctx: &egui::Context) {
        self.active_hotkeys = None; // suelta las combinaciones anteriores antes de registrar las nuevas
        let bindings = self.core.lock().unwrap().settings.hotkeys.bindings();
        let (core, ctx2) = (self.core.clone(), ctx.clone());
        let (listener, failed) = self.hotkeys.register(bindings, Box::new(move |a| {
            core.lock().unwrap().handle(a);
            ctx2.request_repaint();
        }));
        self.active_hotkeys = Some(listener);
        self.hotkey_warning = (!failed.is_empty()).then(|| {
            let names: Vec<_> = failed.iter().map(|a| a.label()).collect();
            format!("Atajos que no funcionan por estar repetidos o en uso en otra app: {}. Cámbialos en Ajustes.", names.join(", "))
        });
    }
}

impl eframe::App for MainWindow {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let close_to_minimize = self.core.lock().unwrap().settings.close_to_minimize;
        if ctx.input(|i| i.viewport().close_requested()) && close_to_minimize && !self.quit {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }

        let mut rebind = false;
        {
            let mut core = self.core.lock().unwrap();
            core.poll();
            match self.tab {
                Tab::Recorder => core.section = Section::Macro,
                Tab::Clicker => core.section = Section::Clicker,
                Tab::Settings => {}
            }
            let status = core.status();

            let margin = egui::Frame::side_top_panel(&ctx.style()).inner_margin(egui::Margin::symmetric(M as i8, S as i8));
            egui::TopBottomPanel::top("top").show_separator_line(false).frame(margin).show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("TinkyNinja");
                    ui.add_space(S);
                    ui.selectable_value(&mut self.tab, Tab::Recorder, "Macros");
                    ui.selectable_value(&mut self.tab, Tab::Clicker, "Autoclicker");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.selectable_value(&mut self.tab, Tab::Settings, "Ajustes");
                    });
                });
            });

            band::show(ctx, &core, &status, &mut self.band);

            egui::TopBottomPanel::bottom("bottom").frame(margin).show(ctx, |ui| {
                ui.label(&core.message);
                if let Some(w) = &self.hotkey_warning {
                    ui.label(w);
                }
                let key = core.settings.hotkeys.emergency.label();
                ui.horizontal(|ui| {
                    ui.small(format!("Para detenerlo todo al instante, pulsa {key}."));
                    // Sin esto no habría forma de cerrar la app cuando la X solo minimiza.
                    if close_to_minimize {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Salir").clicked() {
                                self.quit = true;
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                        });
                    }
                });
            });

            // El margen derecho va dentro, para que la barra de desplazamiento no tape los controles.
            let right = egui::Margin { right: M as i8, ..Default::default() };
            let outer = margin.inner_margin(margin.inner_margin - right);
            egui::CentralPanel::default().frame(outer).show(ctx, |ui| {
                let scroll = egui::ScrollArea::vertical().auto_shrink(false);
                scroll.show(ui, |ui| egui::Frame::new().inner_margin(right).show(ui, |ui| match self.tab {
                    Tab::Recorder => recorder_view::show(ui, &mut core, &status, &mut self.recorder),
                    Tab::Clicker => autoclicker_view::show(ui, &mut core, &status, &mut self.clicker),
                    Tab::Settings => {
                        let before = core.settings.clone();
                        let (hotkeys, folders) = (&*self.hotkeys, &*self.folders);
                        let idle = core.is_idle();
                        settings_view::show(ui, &mut core.settings, &mut self.settings, hotkeys, folders, idle);
                        let s = &core.settings;
                        self.unsaved |= *s != before;
                        if s.dark_theme != before.dark_theme {
                            theme::apply(ctx, s.dark_theme);
                        }
                        rebind = s.hotkeys != before.hotkeys;
                        if s.storage_dir != before.storage_dir {
                            self.recorder.library = core.library();
                        }
                    }
                }));
            });

            if self.tab != Tab::Settings {
                self.settings.cancel_capture();
            }
            // Al arrastrar un valor se guarda una vez, al soltarlo.
            if self.unsaved && !ctx.input(|i| i.pointer.any_down()) {
                core.save_settings();
                self.unsaved = false;
            }

            if !core.is_idle() || self.clicker.capturing() {
                ctx.request_repaint_after(Duration::from_millis(100));
            }
        }

        // Mientras se elige un atajo están todos sueltos, para que pulsarlo no dispare nada.
        // Se sueltan aquí, con `core` ya libre: el hilo de hotkeys podría estar esperándolo.
        if self.settings.capturing() || rebind {
            self.active_hotkeys = None;
        } else if self.active_hotkeys.is_none() && self.hotkeys.pressed().is_none() {
            self.restart_hotkeys(ctx);
        }
        if self.active_hotkeys.is_none() {
            ctx.request_repaint_after(Duration::from_millis(20));
        }
    }
}

impl Drop for MainWindow {
    fn drop(&mut self) {
        // Primero las hotkeys, para que ninguna arranque nada mientras se detiene todo.
        self.active_hotkeys = None;
        self.core.lock().unwrap().handle(Action::Emergency);
    }
}
