mod autoclicker_view;
mod band;
mod main_window;
mod recorder_view;
mod settings_view;
mod theme;
mod widgets;

pub use main_window::MainWindow;

use std::time::Duration;

/// "1 h 02 min 03 s" compacto para la interfaz.
fn format_duration(d: Duration) -> String {
    let s = d.as_secs();
    let ms = d.subsec_millis();
    match (s / 3600, (s / 60) % 60, s % 60) {
        (0, 0, sec) => format!("{sec}.{:01} s", ms / 100),
        (0, m, sec) => format!("{m} min {sec:02} s"),
        (h, m, sec) => format!("{h} h {m:02} min {sec:02} s"),
    }
}
