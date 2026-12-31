use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use super::control::Control;
use super::ports::InputDevice;
use crate::domain::clicker::{ClickType, ClickerConfig, Position, RunMode};

/// Bucle del autoclicker. Corre en su propio hilo hasta terminar o hasta `ctl.stop()`.
pub fn run(cfg: &ClickerConfig, input: &dyn InputDevice, ctl: &Control, clicks: &AtomicU64) {
    let _res = input.precise_timing();
    let interval = cfg.interval();
    let start = Instant::now();
    let end = match cfg.mode {
        RunMode::Duration(secs) => start.checked_add(Duration::from_secs(secs)),
        _ => None,
    };
    let mut next = start;
    loop {
        if let RunMode::Count(n) = cfg.mode {
            if clicks.load(Ordering::Relaxed) >= n {
                break;
            }
        }
        if let Position::Fixed { x, y } = cfg.position {
            input.move_to(x, y);
        }
        match cfg.click {
            ClickType::Single => input.click(cfg.button),
            ClickType::Double => {
                input.click(cfg.button);
                input.click(cfg.button);
            }
            ClickType::Hold(ms) => {
                input.button(cfg.button, true);
                let stopped = ctl.wait_until(Instant::now() + Duration::from_millis(ms)).is_none();
                input.button(cfg.button, false);
                if stopped {
                    break;
                }
            }
        }
        clicks.fetch_add(1, Ordering::Relaxed);

        // Programar por plazos fijos evita que el intervalo se desvíe; si vamos tarde, no acumular clics.
        next += interval;
        let now = Instant::now();
        if next < now {
            next = now;
        }
        if let Some(end) = end {
            if next >= end {
                let _ = ctl.wait_until(end);
                break;
            }
        }
        if ctl.wait_until(next).is_none() {
            break;
        }
    }
}
