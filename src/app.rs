//! Estado central sin interfaz: lo usan tanto la ventana como el hilo de hotkeys.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::autoclicker::engine;
use crate::config::settings::Settings;
use crate::input::hotkeys::Action;
use crate::recorder::capture::Capture;
use crate::recorder::events::Macro;
use crate::recorder::playback;
use crate::utils::Control;

/// Solo puede haber una automatización a la vez.
enum Job {
    Idle,
    Clicking { ctl: Arc<Control>, clicks: Arc<AtomicU64>, started: Instant, handle: JoinHandle<()> },
    Recording { capture: Capture, started: Instant },
    Playing { ctl: Arc<Control>, reps: Arc<AtomicU32>, started: Instant, handle: JoinHandle<()> },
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
}

impl Core {
    pub fn new(settings: Settings) -> Self {
        Core { settings, section: Section::Macro, current: None, message: "Listo".into(), last_clicks: 0, job: Job::Idle }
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
            Job::Idle => Status { activity: Activity::Idle, elapsed: Duration::ZERO, clicks: self.last_clicks, reps: 0 },
            Job::Clicking { clicks, started, .. } => Status {
                activity: Activity::Clicking,
                elapsed: started.elapsed(),
                clicks: clicks.load(Ordering::Relaxed),
                reps: 0,
            },
            Job::Recording { started, .. } => {
                Status { activity: Activity::Recording, elapsed: started.elapsed(), clicks: 0, reps: 0 }
            }
            Job::Playing { ctl, reps, started, .. } => Status {
                activity: if ctl.is_paused() { Activity::Paused } else { Activity::Playing },
                elapsed: started.elapsed(),
                clicks: 0,
                reps: reps.load(Ordering::Relaxed),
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
        let _ = self.settings.save();
        let ctl = Arc::new(Control::default());
        let clicks = Arc::new(AtomicU64::new(0));
        let (c, n) = (ctl.clone(), clicks.clone());
        let handle = thread::spawn(move || engine::run(&cfg, &c, &n));
        self.job = Job::Clicking { ctl, clicks, started: Instant::now(), handle };
        self.message = "Autoclicker en marcha".into();
    }

    pub fn start_recording(&mut self) {
        if self.busy() {
            return;
        }
        let ignore = self.settings.hotkeys.bindings().iter().map(|(_, h)| h.key).collect();
        match Capture::start(ignore) {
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
        let _ = self.settings.save();
        let ctl = Arc::new(Control::default());
        let reps = Arc::new(AtomicU32::new(0));
        let (c, r) = (ctl.clone(), reps.clone());
        let handle = thread::spawn(move || playback::play(&m, opts, &c, &r));
        self.job = Job::Playing { ctl, reps, started: Instant::now(), handle };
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
