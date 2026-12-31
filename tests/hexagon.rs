//! Prueba los casos de uso con adaptadores falsos, sin tocar el ratón, el teclado ni el disco.

use std::any::Any;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tinkyninja::application::control::Control;
use tinkyninja::application::core::Core;
use tinkyninja::application::player::{play, Progress};
use tinkyninja::application::ports::*;
use tinkyninja::application::clicker;
use tinkyninja::domain::clicker::{ClickerConfig, RunMode};
use tinkyninja::domain::hotkeys::Hotkey;
use tinkyninja::domain::input::MouseButton;
use tinkyninja::domain::macros::{Event, EventKind, Macro};
use tinkyninja::domain::playback::{PlaybackOptions, Repeat};
use tinkyninja::domain::settings::Settings;

#[derive(Default)]
struct FakeInput(Mutex<Vec<String>>);

impl FakeInput {
    fn log(&self, s: String) {
        self.0.lock().unwrap().push(s);
    }
}

impl InputDevice for FakeInput {
    fn move_to(&self, x: i32, y: i32) {
        self.log(format!("move {x},{y}"));
    }
    fn button(&self, b: MouseButton, down: bool) {
        self.log(format!("button {b:?} {down}"));
    }
    fn click(&self, b: MouseButton) {
        self.log(format!("click {b:?}"));
    }
    fn scroll(&self, delta: i32) {
        self.log(format!("scroll {delta}"));
    }
    fn key(&self, vk: u16, _: u16, _: bool, down: bool) {
        self.log(format!("key {vk} {down}"));
    }
    fn cursor_pos(&self) -> (i32, i32) {
        (0, 0)
    }
    fn precise_timing(&self) -> Box<dyn Any> {
        Box::new(())
    }
}

struct FakeRecorder(Vec<Event>);

impl InputRecorder for FakeRecorder {
    fn start(&self, _: Vec<Hotkey>) -> Result<Box<dyn RecordingSession>, String> {
        Ok(Box::new(FakeRecorder(self.0.clone())))
    }
}

impl RecordingSession for FakeRecorder {
    fn stop(self: Box<Self>) -> Vec<Event> {
        self.0
    }
}

struct NoStorage;

impl MacroRepository for NoStorage {
    fn save(&self, _: &Path, _: &Macro) -> Result<PathBuf, String> {
        Err("sin disco".into())
    }
    fn load(&self, _: &Path) -> Result<Macro, String> {
        Err("sin disco".into())
    }
    fn rename(&self, _: &Path, _: &str) -> Result<PathBuf, String> {
        Err("sin disco".into())
    }
    fn delete(&self, _: &Path) -> Result<(), String> {
        Err("sin disco".into())
    }
    fn list(&self, _: &Path) -> Vec<Entry> {
        vec![]
    }
}

impl SettingsRepository for NoStorage {
    fn load(&self) -> (Settings, Option<String>) {
        (Settings::default(), None)
    }
    fn save(&self, _: &Settings) -> Result<(), String> {
        Ok(())
    }
}

#[test]
fn records_and_replays_wheel_both_ways() {
    let input = Arc::new(FakeInput::default());
    let events = vec![
        Event { t_ms: 0, kind: EventKind::MouseWheel { delta: 120, x: 1, y: 2 } },
        Event { t_ms: 5, kind: EventKind::MouseWheel { delta: -240, x: 3, y: 4 } },
        Event { t_ms: 6, kind: EventKind::MouseDown { button: MouseButton::Left, x: 3, y: 4 } },
    ];
    let ports = Ports {
        input: input.clone(),
        recorder: Box::new(FakeRecorder(events)),
        macros: Box::new(NoStorage),
        settings: Box::new(NoStorage),
    };
    let mut core = Core::new(Settings::default(), ports);
    core.start_recording();
    core.stop_all();
    core.play();
    let t0 = Instant::now();
    while !core.is_idle() {
        assert!(t0.elapsed() < Duration::from_secs(5), "la reproducción no termina");
        std::thread::sleep(Duration::from_millis(5));
        core.poll();
    }
    // El último `false` es el botón que quedó pulsado y se suelta al terminar.
    assert_eq!(
        *input.0.lock().unwrap(),
        ["move 1,2", "scroll 120", "move 3,4", "scroll -240", "move 3,4", "button Left true", "button Left false"]
    );
    assert!(!core.save_macro("x"));
    assert_eq!(core.message, "sin disco");
}

#[test]
fn releases_held_keys_between_repetitions() {
    let input = FakeInput::default();
    let m = Macro::new("m", vec![Event { t_ms: 0, kind: EventKind::KeyDown { vk: 17, scan: 0, extended: false } }]);
    let opts = PlaybackOptions { repeat: Repeat::Times(2), speed: 1.0 };
    play(&m, opts, &input, &Control::default(), &Progress::default());
    assert_eq!(*input.0.lock().unwrap(), ["key 17 true", "key 17 false", "key 17 true", "key 17 false"]);
}

#[test]
fn huge_duration_does_not_crash_the_clicker() {
    let input = FakeInput::default();
    let cfg = ClickerConfig { mode: RunMode::Duration(u64::MAX), ..Default::default() };
    let ctl = Control::default();
    ctl.stop();
    clicker::run(&cfg, &input, &ctl, &AtomicU64::new(0));
    assert_eq!(*input.0.lock().unwrap(), ["click Left"]);
}

#[test]
fn inner_layers_do_not_depend_on_outer_ones() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for (layer, banned) in [
        ("domain", &["adapters", "application", "windows::", "eframe", "std::fs"][..]),
        ("application", &["crate::adapters", "windows::", "eframe", "std::fs"][..]),
    ] {
        for f in std::fs::read_dir(src.join(layer)).unwrap() {
            let path = f.unwrap().path();
            let text = std::fs::read_to_string(&path).unwrap();
            for b in banned {
                assert!(!text.contains(b), "{} usa {b}", path.display());
            }
        }
    }
}
