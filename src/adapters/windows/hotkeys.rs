use std::sync::mpsc;
use std::thread::{self, JoinHandle};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::domain::hotkeys::{key_options, Action, Hotkey};

fn modifiers(h: &Hotkey) -> HOT_KEY_MODIFIERS {
    let mut m = MOD_NOREPEAT;
    if h.ctrl {
        m |= MOD_CONTROL;
    }
    if h.alt {
        m |= MOD_ALT;
    }
    if h.shift {
        m |= MOD_SHIFT;
    }
    m
}

pub fn is_down(vk: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(vk.0 as i32) < 0 }
}

pub fn pressed() -> Option<Hotkey> {
    let key = key_options().into_iter().find(|&vk| is_down(VIRTUAL_KEY(vk as u16)))?;
    Some(Hotkey { ctrl: is_down(VK_CONTROL), alt: is_down(VK_MENU), shift: is_down(VK_SHIFT), key })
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
                .filter(|(i, (_, h))| RegisterHotKey(None, *i as i32 + 1, modifiers(h), h.key).is_err())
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
