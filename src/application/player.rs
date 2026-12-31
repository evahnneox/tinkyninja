use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use super::control::Control;
use super::ports::InputDevice;
use crate::domain::input::MouseButton;
use crate::domain::macros::{EventKind, Macro};
use crate::domain::playback::{PlaybackOptions, Repeat};

/// Teclas y botones pulsados por la macro, para soltarlos si se detiene a mitad.
#[derive(Default)]
struct Held {
    buttons: Vec<MouseButton>,
    keys: Vec<(u16, u16, bool)>,
}

impl Held {
    fn apply(&mut self, input: &dyn InputDevice, kind: EventKind) {
        match kind {
            EventKind::MouseMove { x, y } => input.move_to(x, y),
            EventKind::MouseDown { button, x, y } => {
                input.move_to(x, y);
                input.button(button, true);
                self.buttons.push(button);
            }
            EventKind::MouseUp { button, x, y } => {
                input.move_to(x, y);
                input.button(button, false);
                self.buttons.retain(|b| *b != button);
            }
            EventKind::MouseWheel { delta, x, y } => {
                input.move_to(x, y);
                input.scroll(delta);
            }
            EventKind::KeyDown { vk, scan, extended } => {
                input.key(vk, scan, extended, true);
                if !self.keys.contains(&(vk, scan, extended)) {
                    self.keys.push((vk, scan, extended));
                }
            }
            EventKind::KeyUp { vk, scan, extended } => {
                input.key(vk, scan, extended, false);
                self.keys.retain(|k| *k != (vk, scan, extended));
            }
        }
    }

    fn release_all(&mut self, input: &dyn InputDevice) {
        for b in self.buttons.drain(..) {
            input.button(b, false);
        }
        for (vk, scan, ext) in self.keys.drain(..) {
            input.key(vk, scan, ext, false);
        }
    }
}

/// Avance de la reproducción, para mostrarlo.
#[derive(Default)]
pub struct Progress {
    /// Repeticiones completas.
    pub reps: AtomicU32,
    /// Momento de la macro del último evento reproducido.
    pub position_ms: AtomicU64,
}

/// Reproduce la macro respetando los tiempos.
pub fn play(m: &Macro, opts: PlaybackOptions, input: &dyn InputDevice, ctl: &Control, progress: &Progress) {
    let _res = input.precise_timing();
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
            progress.position_ms.store(e.t_ms, Ordering::Relaxed);
            held.apply(input, e.kind);
        }
        // Lo que la grabación dejó pulsado no debe seguir así en la siguiente repetición.
        held.release_all(input);
        rep += 1;
        progress.reps.store(rep, Ordering::Relaxed);
        // Evita un bucle de CPU al 100 % si la macro está vacía y se repite sin fin.
        if m.events.is_empty() && ctl.wait_until(Instant::now() + Duration::from_millis(100)).is_none() {
            break;
        }
    }
    held.release_all(input);
}
