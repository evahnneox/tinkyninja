//! Estado central sin interfaz: lo usan tanto la ventana como el hilo de hotkeys.

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use super::control::Control;
use super::player::Progress;
use super::ports::{Entry, Ports, RecordingSession};
use super::{clicker, player};
use crate::domain::hotkeys::Action;
use crate::domain::macros::Macro;
use crate::domain::settings::Settings;

/// Solo puede haber una automatización a la vez.
enum Job {
    Idle,
    Clicking { ctl: Arc<Control>, clicks: Arc<AtomicU64>, started: Instant, handle: JoinHandle<()> },
    Recording { capture: Box<dyn RecordingSession>, started: Instant },
    Playing { ctl: Arc<Control>, progress: Arc<Progress>, started: Instant, handle: JoinHandle<()> },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Activity {
    Idle,
    Clicking,
    Recording,
    Playing,
    Paused,
}

pub struct Status {
    pub activity: Activity,
    pub elapsed: Duration,
    pub clicks: u64,
    pub reps: u32,
    /// Punto de la macro por el que va la reproducción.
    pub position_ms: u64,
}

/// Pestaña elegida por última vez; decide qué inicia la hotkey "Iniciar".
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Macro,
    Clicker,
}

pub struct Core {
    pub settings: Settings,
    pub section: Section,
    pub current: Option<Arc<Macro>>,
    /// Último mensaje para el usuario (resultado o error).
    pub message: String,
    pub last_clicks: u64,
    job: Job,
    ports: Ports,
}

impl Core {
    pub fn new(settings: Settings, ports: Ports) -> Self {
        Core {
            settings,
            section: Section::Macro,
            current: None,
            message: "Listo".into(),
            last_clicks: 0,
            job: Job::Idle,
            ports,
        }
    }

    /// Detecta automatizaciones que terminaron solas.
    pub fn poll(&mut self) {
        let finished = match &self.job {
            Job::Clicking { handle, .. } | Job::Playing { handle, .. } => handle.is_finished(),
            _ => false,
        };
        if finished {
            self.finish_job("Terminado");
        }
    }

    pub fn status(&self) -> Status {
        match &self.job {
            Job::Idle => Status { activity: Activity::Idle, elapsed: Duration::ZERO, clicks: self.last_clicks, reps: 0, position_ms: 0 },
            Job::Clicking { clicks, started, .. } => Status {
                activity: Activity::Clicking,
                elapsed: started.elapsed(),
                clicks: clicks.load(Ordering::Relaxed),
                reps: 0,
                position_ms: 0,
            },
            Job::Recording { started, .. } => {
                Status { activity: Activity::Recording, elapsed: started.elapsed(), clicks: 0, reps: 0, position_ms: 0 }
            }
            Job::Playing { ctl, progress, started, .. } => Status {
                activity: if ctl.is_paused() { Activity::Paused } else { Activity::Playing },
                elapsed: started.elapsed(),
                clicks: 0,
                reps: progress.reps.load(Ordering::Relaxed),
                position_ms: progress.position_ms.load(Ordering::Relaxed),
            },
        }
    }

    pub fn is_idle(&self) -> bool {
        matches!(self.job, Job::Idle)
    }

    pub fn handle(&mut self, a: Action) {
        self.poll();
        match a {
            Action::ToggleClicker => {
                if matches!(self.job, Job::Clicking { .. }) {
                    self.stop_all();
                } else {
                    self.start_clicker();
                }
            }
            Action::StartRecording => self.start_recording(),
            Action::Start => match self.section {
                Section::Clicker => self.start_clicker(),
                Section::Macro => self.play(),
            },
            Action::Stop => self.stop_all(),
            Action::TogglePause => self.toggle_pause(),
            Action::Emergency => {
                self.stop_all();
                self.message = "Parada de emergencia".into();
            }
        }
    }

    fn busy(&mut self) -> bool {
        if self.is_idle() {
            return false;
        }
        self.message = "Ya hay una automatización en curso".into();
        true
    }

    pub fn start_clicker(&mut self) {
        if self.busy() {
            return;
        }
        let cfg = self.settings.clicker.clone();
        if let Err(e) = cfg.validate(self.settings.min_interval_ms) {
            self.message = e;
            return;
        }
        let _ = self.ports.settings.save(&self.settings);
        let ctl = Arc::new(Control::default());
        let clicks = Arc::new(AtomicU64::new(0));
        let (input, c, n) = (self.ports.input.clone(), ctl.clone(), clicks.clone());
        let handle = thread::spawn(move || clicker::run(&cfg, &*input, &c, &n));
        self.job = Job::Clicking { ctl, clicks, started: Instant::now(), handle };
        self.message = "Autoclicker en marcha".into();
    }

    pub fn start_recording(&mut self) {
        if self.busy() {
            return;
        }
        let hotkeys = self.settings.hotkeys.bindings().into_iter().map(|(_, h)| h).collect();
        match self.ports.recorder.start(hotkeys) {
            Ok(capture) => {
                self.job = Job::Recording { capture, started: Instant::now() };
                self.message = "Grabando…".into();
            }
            Err(e) => self.message = e,
        }
    }

    pub fn stop_recording(&mut self) {
        if !matches!(self.job, Job::Recording { .. }) {
            return;
        }
        if let Job::Recording { capture, .. } = std::mem::replace(&mut self.job, Job::Idle) {
            let events = capture.stop();
            self.message = format!("Grabación terminada: {} eventos (sin guardar)", events.len());
            self.current = Some(Arc::new(Macro::new("Nueva macro", events)));
        }
    }

    pub fn play(&mut self) {
        if self.busy() {
            return;
        }
        let Some(m) = self.current.clone() else {
            self.message = "No hay ninguna macro cargada".into();
            return;
        };
        let opts = self.settings.playback;
        if let Err(e) = opts.validate() {
            self.message = e;
            return;
        }
        let _ = self.ports.settings.save(&self.settings);
        let ctl = Arc::new(Control::default());
        let progress = Arc::new(Progress::default());
        let (input, c, r) = (self.ports.input.clone(), ctl.clone(), progress.clone());
        let handle = thread::spawn(move || player::play(&m, opts, &*input, &c, &r));
        self.job = Job::Playing { ctl, progress, started: Instant::now(), handle };
        self.message = "Reproduciendo".into();
    }

    pub fn toggle_pause(&mut self) {
        if let Job::Playing { ctl, .. } = &self.job {
            ctl.toggle_pause();
            self.message = if ctl.is_paused() { "En pausa" } else { "Reproduciendo" }.into();
        }
    }

    /// Detiene cualquier automatización en curso y espera a que su hilo termine.
    pub fn stop_all(&mut self) {
        if let Job::Clicking { ctl, .. } | Job::Playing { ctl, .. } = &self.job {
            ctl.stop();
        }
        if matches!(self.job, Job::Recording { .. }) {
            self.stop_recording();
        } else {
            self.finish_job("Detenido");
        }
    }

    pub fn cursor_pos(&self) -> (i32, i32) {
        self.ports.input.cursor_pos()
    }

    pub fn save_settings(&mut self) {
        self.message = match self.ports.settings.save(&self.settings) {
            Ok(()) => "Ajustes guardados".into(),
            Err(e) => e,
        };
    }

    pub fn library(&self) -> Vec<Entry> {
        self.ports.macros.list(&self.settings.storage_dir)
    }

    /// Guarda la macro actual con ese nombre. Devuelve si se pudo.
    pub fn save_macro(&mut self, name: &str) -> bool {
        let Some(m) = &self.current else {
            return false;
        };
        let mut m = (**m).clone();
        m.name = name.trim().to_string();
        match self.ports.macros.save(&self.settings.storage_dir, &m) {
            Ok(_) => {
                self.message = format!("Guardada \"{}\"", m.name);
                self.current = Some(Arc::new(m));
                true
            }
            Err(e) => {
                self.message = e;
                false
            }
        }
    }

    pub fn load_macro(&mut self, path: &Path) {
        match self.ports.macros.load(path) {
            Ok(m) => {
                self.message = format!("Cargada \"{}\"", m.name);
                self.current = Some(Arc::new(m));
            }
            Err(e) => self.message = e,
        }
    }

    pub fn rename_macro(&mut self, path: &Path, name: &str) {
        self.message = match self.ports.macros.rename(path, name) {
            Ok(_) => "Macro renombrada".into(),
            Err(e) => e,
        };
    }

    pub fn delete_macro(&mut self, e: &Entry) {
        self.message = match self.ports.macros.delete(&e.path) {
            Ok(()) => format!("Eliminada \"{}\"", e.name),
            Err(err) => err,
        };
    }

    fn finish_job(&mut self, msg: &str) {
        match std::mem::replace(&mut self.job, Job::Idle) {
            Job::Idle => return,
            Job::Clicking { clicks, handle, .. } => {
                let _ = handle.join();
                self.last_clicks = clicks.load(Ordering::Relaxed);
            }
            Job::Playing { handle, .. } => {
                let _ = handle.join();
            }
            Job::Recording { capture, .. } => {
                capture.stop();
            }
        }
        self.message = msg.into();
    }
}

impl Drop for Core {
    fn drop(&mut self) {
        self.stop_all();
    }
}
