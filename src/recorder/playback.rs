use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use super::events::{EventKind, Macro};
use crate::input::{keyboard, mouse};
use crate::utils::{Control, TimerResolution};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Repeat {
    Times(u32),
    Infinite,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlaybackOptions {
    pub repeat: Repeat,
    pub speed: f32,
}

impl Default for PlaybackOptions {
    fn default() -> Self {
        PlaybackOptions { repeat: Repeat::Times(1), speed: 1.0 }
    }
}

impl PlaybackOptions {
    pub fn validate(&self) -> Result<(), String> {
        if !(0.1..=10.0).contains(&self.speed) {
            return Err("La velocidad debe estar entre 0.1x y 10x".into());
        }
        if self.repeat == Repeat::Times(0) {
            return Err("Las repeticiones deben ser al menos 1".into());
        }
        Ok(())
    }
}

/// Teclas y botones pulsados por la macro, para soltarlos si se detiene a mitad.
#[derive(Default)]
struct Held {
    buttons: Vec<mouse::MouseButton>,
    keys: Vec<(u16, u16, bool)>,
}

impl Held {
    fn apply(&mut self, kind: EventKind) {
        match kind {
            EventKind::MouseMove { x, y } => mouse::move_to(x, y),
            EventKind::MouseDown { button, x, y } => {
                mouse::move_to(x, y);
                mouse::button(button, true);
                self.buttons.push(button);
            }
            EventKind::MouseUp { button, x, y } => {
                mouse::move_to(x, y);
                mouse::button(button, false);
                self.buttons.retain(|b| *b != button);
            }
            EventKind::KeyDown { vk, scan, extended } => {
                keyboard::key(vk, scan, extended, true);
                if !self.keys.contains(&(vk, scan, extended)) {
                    self.keys.push((vk, scan, extended));
                }
            }
            EventKind::KeyUp { vk, scan, extended } => {
                keyboard::key(vk, scan, extended, false);
                self.keys.retain(|k| *k != (vk, scan, extended));
            }
        }
    }

    fn release_all(&mut self) {
        for b in self.buttons.drain(..) {
            mouse::button(b, false);
        }
        for (vk, scan, ext) in self.keys.drain(..) {
            keyboard::key(vk, scan, ext, false);
        }
    }
}

/// Reproduce la macro respetando los tiempos; `reps_done` cuenta repeticiones completas.
pub fn play(m: &Macro, opts: PlaybackOptions, ctl: &Control, reps_done: &AtomicU32) {
    let _res = TimerResolution::new();
    let mut held = Held::default();
    let mut rep = 0;
    'outer: while match opts.repeat {
        Repeat::Times(n) => rep < n,
        Repeat::Infinite => true,
    } {
        let start = Instant::now();
        let mut shift = Duration::ZERO;
        for e in &m.events {
            let at = start + shift + Duration::from_secs_f64(e.t_ms as f64 / 1000.0 / opts.speed as f64);
            match ctl.wait_until(at) {
                None => break 'outer,
                Some(paused) => shift += paused,
            }
            held.apply(e.kind);
        }
        rep += 1;
        reps_done.store(rep, Ordering::Relaxed);
        // Evita un bucle de CPU al 100 % si la macro está vacía y se repite sin fin.
        if m.events.is_empty() && ctl.wait_until(Instant::now() + Duration::from_millis(100)).is_none() {
            break;
        }
    }
    held.release_all();
}
