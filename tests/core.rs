use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use tinkyninja::adapters::storage::macros::JsonMacros;
use tinkyninja::application::control::Control;
use tinkyninja::application::ports::MacroRepository;
use tinkyninja::domain::clicker::{ClickType, ClickerConfig, Position, RunMode};
use tinkyninja::domain::hotkeys::{Action, Hotkey};
use tinkyninja::domain::input::MouseButton;
use tinkyninja::domain::macros::{validate, Event, EventKind, Macro};
use tinkyninja::domain::settings::Settings;

fn sample() -> Macro {
    Macro::new(
        "Prueba",
        vec![
            Event { t_ms: 0, kind: EventKind::MouseMove { x: 10, y: 20 } },
            Event { t_ms: 15, kind: EventKind::MouseDown { button: MouseButton::Left, x: 10, y: 20 } },
            Event { t_ms: 40, kind: EventKind::KeyDown { vk: 0x41, scan: 30, extended: false } },
            Event { t_ms: 60, kind: EventKind::MouseWheel { delta: -120, x: 10, y: 20 } },
        ],
    )
}

#[test]
fn macro_save_load_rename_delete() {
    let dir = std::env::temp_dir().join(format!("tinkyninja-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let m = sample();
    assert_eq!(m.duration_ms, 60);

    let path = JsonMacros.save(&dir, &m).unwrap();
    assert_eq!(JsonMacros.load(&path).unwrap(), m);
    assert!(JsonMacros.save(&dir, &m).is_err(), "no debe sobrescribir");

    let renamed = JsonMacros.rename(&path, "Otra/../nombre").unwrap();
    assert!(!path.exists());
    assert_eq!(renamed.parent(), Some(dir.as_path()), "el nombre no puede salir de la carpeta");
    let list = JsonMacros.list(&dir);
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].events, 4);

    let recased = JsonMacros.rename(&renamed, "OTRA/../nombre").unwrap();
    assert_eq!(JsonMacros.load(&recased).unwrap().name, "OTRA/../nombre", "cambiar solo mayúsculas no pierde la macro");
    let reserved = JsonMacros.rename(&recased, "nul").unwrap();
    assert_eq!(reserved.file_name().unwrap(), "_nul.json");
    let renamed = JsonMacros.rename(&reserved, "Final").unwrap();

    JsonMacros.delete(&renamed).unwrap();
    assert!(JsonMacros.list(&dir).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn rejects_future_or_unordered_macros() {
    let mut m = sample();
    m.format_version = 99;
    assert!(validate(m).is_err());
    let mut m = sample();
    m.events.swap(0, 2);
    assert!(validate(m).is_err());
}

#[test]
fn clicker_interval_and_validation() {
    let mut c = ClickerConfig { hours: 1, minutes: 2, seconds: 3, millis: 4, ..Default::default() };
    assert_eq!(c.interval(), Duration::from_millis(3_723_004));
    c.set_interval_ms(250);
    assert_eq!(c.interval(), Duration::from_millis(250));
    assert!(c.validate(1).is_ok());
    assert!(c.validate(500).is_err(), "respeta el mínimo de seguridad");
    c.mode = RunMode::Count(0);
    assert!(c.validate(1).is_err());
    c.mode = RunMode::Infinite;
    c.click = ClickType::Hold(250);
    assert!(c.validate(1).is_err(), "mantener debe ser menor que el intervalo");
    c.set_interval_ms(0);
    c.click = ClickType::Single;
    assert!(c.validate(1).is_err());
}

#[test]
fn hotkeys_detect_duplicates_and_blocked_typing() {
    let s = Settings::default();
    assert_eq!(s.hotkeys.owner(Hotkey::key(0x75)), Some(Action::ToggleClicker));
    assert_eq!(s.hotkeys.owner(Hotkey { ctrl: true, ..Hotkey::key(0x75) }), None, "con Ctrl es otra combinación");
    assert!(Hotkey::key(0x41).blocks_typing());
    assert!(Hotkey { shift: true, ..Hotkey::key(0x41) }.blocks_typing());
    assert!(!Hotkey { ctrl: true, ..Hotkey::key(0x41) }.blocks_typing());
    assert!(!Hotkey::key(0x75).blocks_typing());
}

#[test]
fn settings_roundtrip_toml() {
    let mut s = Settings::default();
    s.clicker.mode = RunMode::Duration(30);
    s.clicker.position = Position::Fixed { x: -5, y: 7 };
    s.clicker.click = ClickType::Hold(20);
    let text = toml::to_string_pretty(&s).unwrap();
    assert_eq!(toml::from_str::<Settings>(&text).unwrap(), s);
}

#[test]
fn control_stop_wakes_waiter_immediately() {
    let ctl = Arc::new(Control::default());
    let c = ctl.clone();
    let t0 = Instant::now();
    let h = thread::spawn(move || c.wait_until(Instant::now() + Duration::from_secs(10)));
    thread::sleep(Duration::from_millis(30));
    ctl.stop();
    assert_eq!(h.join().unwrap(), None);
    assert!(t0.elapsed() < Duration::from_secs(1));
}

#[test]
fn control_pause_freezes_clock() {
    let ctl = Control::default();
    ctl.toggle_pause();
    let ctl = Arc::new(ctl);
    let c = ctl.clone();
    let h = thread::spawn(move || c.wait_until(Instant::now() + Duration::from_millis(20)));
    thread::sleep(Duration::from_millis(100));
    assert!(!h.is_finished(), "en pausa no debe terminar la espera");
    ctl.toggle_pause();
    let paused = h.join().unwrap().unwrap();
    assert!(paused >= Duration::from_millis(80));
}
