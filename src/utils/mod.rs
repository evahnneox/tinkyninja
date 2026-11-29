use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

/// Señal de parada y pausa compartida entre la interfaz y un hilo de automatización.
#[derive(Default)]
pub struct Control {
    state: Mutex<State>,
    cv: Condvar,
}

#[derive(Default)]
struct State {
    stop: bool,
    paused: bool,
}

impl Control {
    pub fn stop(&self) {
        self.state.lock().unwrap().stop = true;
        self.cv.notify_all();
    }

    pub fn toggle_pause(&self) {
        let mut s = self.state.lock().unwrap();
        s.paused = !s.paused;
        self.cv.notify_all();
    }

    pub fn is_paused(&self) -> bool {
        self.state.lock().unwrap().paused
    }

    /// Espera hasta `deadline` sin consumir CPU; mientras está en pausa el reloj se congela.
    /// Devuelve `None` si se pidió parar, o el tiempo que estuvo en pausa.
    pub fn wait_until(&self, mut deadline: Instant) -> Option<Duration> {
        let mut paused_for = Duration::ZERO;
        let mut s = self.state.lock().unwrap();
        loop {
            if s.stop {
                return None;
            }
            if s.paused {
                let t0 = Instant::now();
                s = self.cv.wait_while(s, |s| s.paused && !s.stop).unwrap();
                paused_for += t0.elapsed();
                deadline += t0.elapsed();
                continue;
            }
            let now = Instant::now();
            if now >= deadline {
                return Some(paused_for);
            }
            s = self.cv.wait_timeout(s, deadline - now).unwrap().0;
        }
    }
}

/// Sube la precisión del temporizador de Windows a 1 ms solo mientras existe.
pub struct TimerResolution;

impl TimerResolution {
    pub fn new() -> Self {
        unsafe { windows::Win32::Media::timeBeginPeriod(1) };
        TimerResolution
    }
}

impl Drop for TimerResolution {
    fn drop(&mut self) {
        unsafe { windows::Win32::Media::timeEndPeriod(1) };
    }
}

/// "1 h 02 min 03 s" compacto para la interfaz.
pub fn format_duration(d: Duration) -> String {
    let s = d.as_secs();
    let ms = d.subsec_millis();
    match (s / 3600, (s / 60) % 60, s % 60) {
        (0, 0, sec) => format!("{sec}.{:01} s", ms / 100),
        (0, m, sec) => format!("{m} min {sec:02} s"),
        (h, m, sec) => format!("{h} h {m:02} min {sec:02} s"),
    }
}
