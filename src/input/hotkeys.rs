use serde::{Deserialize, Serialize};
use std::sync::mpsc;
use std::thread::{self, JoinHandle};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    ToggleClicker,
    StartRecording,
    /// Inicia el autoclicker o la macro según la pestaña abierta.
    Start,
    Stop,
    TogglePause,
    Emergency,
}

impl Action {
    pub const ALL: [Action; 6] = [
        Action::ToggleClicker,
        Action::StartRecording,
        Action::Start,
        Action::Stop,
        Action::TogglePause,
        Action::Emergency,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Action::ToggleClicker => "Iniciar/detener autoclicker",
            Action::StartRecording => "Iniciar grabación",
            Action::Start => "Iniciar (según la pestaña)",
            Action::Stop => "Detener",
            Action::TogglePause => "Pausar/reanudar",
            Action::Emergency => "Parada de emergencia",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hotkey {
    #[serde(default)]
    pub ctrl: bool,
    #[serde(default)]
    pub alt: bool,
    #[serde(default)]
    pub shift: bool,
    /// Código de tecla virtual de Windows.
    pub key: u32,
}

impl Hotkey {
    pub const fn key(vk: u32) -> Self {
        Hotkey { ctrl: false, alt: false, shift: false, key: vk }
    }

    pub fn label(&self) -> String {
        let mut s = String::new();
        for (on, name) in [(self.ctrl, "Ctrl+"), (self.alt, "Alt+"), (self.shift, "Mayús+")] {
            if on {
                s.push_str(name);
            }
        }
        s + &key_name(self.key)
    }

    fn modifiers(&self) -> HOT_KEY_MODIFIERS {
        let mut m = MOD_NOREPEAT;
        if self.ctrl {
            m |= MOD_CONTROL;
        }
        if self.alt {
            m |= MOD_ALT;
        }
        if self.shift {
            m |= MOD_SHIFT;
        }
        m
    }
}

/// Teclas que se ofrecen en la configuración. F12 queda fuera: Windows la reserva al depurador.
pub fn key_options() -> Vec<u32> {
    let mut v: Vec<u32> = (0x70..=0x7A).collect(); // F1-F11
    v.extend([0x13, 0x2D, 0x24, 0x23, 0x21, 0x22, 0x91]); // Pausa, Insert, Inicio, Fin, RePág, AvPág, BloqDespl
    v.extend(0x41..=0x5A); // A-Z
    v.extend(0x30..=0x39); // 0-9
    v
}

pub fn key_name(vk: u32) -> String {
    match vk {
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        0x30..=0x39 | 0x41..=0x5A => char::from(vk as u8).to_string(),
        0x13 => "Pausa".into(),
        0x2D => "Insert".into(),
        0x24 => "Inicio".into(),
        0x23 => "Fin".into(),
        0x21 => "RePág".into(),
        0x22 => "AvPág".into(),
        0x91 => "BloqDespl".into(),
        _ => format!("0x{vk:02X}"),
    }
}

/// Hilo que registra las hotkeys globales con `RegisterHotKey` y avisa de cada pulsación.
pub struct HotkeyListener {
    thread_id: u32,
    handle: Option<JoinHandle<()>>,
}

impl HotkeyListener {
    /// Devuelve el listener y las acciones cuya combinación ya está ocupada por otra app o repetida.
    pub fn start(
        bindings: Vec<(Action, Hotkey)>,
        on_action: impl Fn(Action) + Send + 'static,
    ) -> (Self, Vec<Action>) {
        let (tx, rx) = mpsc::channel();
        let handle = thread::spawn(move || unsafe {
            let mut msg = MSG::default();
            let _ = PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE); // crea la cola de mensajes
            let failed: Vec<Action> = bindings
                .iter()
                .enumerate()
                .filter(|(i, (_, h))| RegisterHotKey(None, *i as i32 + 1, h.modifiers(), h.key).is_err())
                .map(|(_, (a, _))| *a)
                .collect();
            let _ = tx.send((GetCurrentThreadId(), failed));
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                if msg.message == WM_HOTKEY {
                    if let Some((a, _)) = bindings.get(msg.wParam.0.wrapping_sub(1)) {
                        on_action(*a);
                    }
                }
            }
            for i in 0..bindings.len() {
                let _ = UnregisterHotKey(None, i as i32 + 1);
            }
        });
        let (thread_id, failed) = rx.recv().expect("el hilo de hotkeys terminó al arrancar");
        (HotkeyListener { thread_id, handle: Some(handle) }, failed)
    }
}

impl Drop for HotkeyListener {
    fn drop(&mut self) {
        unsafe {
            let _ = PostThreadMessageW(self.thread_id, WM_QUIT, WPARAM(0), LPARAM(0));
        }
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}
