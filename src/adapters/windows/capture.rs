use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Mutex;
use std::thread::{self, JoinHandle};
use std::time::Instant;
use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{GetCurrentProcessId, GetCurrentThreadId};
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_CONTROL, VK_MENU, VK_SHIFT};
use windows::Win32::UI::WindowsAndMessaging::*;

use super::hotkeys::is_down;
use super::SYNTHETIC_TAG;
use crate::application::ports::RecordingSession;
use crate::domain::hotkeys::Hotkey;
use crate::domain::input::MouseButton;
use crate::domain::macros::{Event, EventKind};

struct Sink {
    tx: Sender<Event>,
    start: Instant,
    hotkeys: Vec<Hotkey>,
    /// Lo pulsado durante la grabación: si se pulsó antes o no se grabó, tampoco se graba al soltarlo.
    buttons: Vec<MouseButton>,
    keys: Vec<u16>,
}

// Los hooks de Windows son funciones libres: el destino de los eventos va en un global.
static SINK: Mutex<Option<Sink>> = Mutex::new(None);

impl Sink {
    fn push(&mut self, kind: EventKind) {
        match kind {
            EventKind::MouseDown { button, .. } => self.buttons.push(button),
            EventKind::MouseUp { button, .. } if !remove(&mut self.buttons, button) => return,
            EventKind::KeyDown { vk, .. } if !self.keys.contains(&vk) => self.keys.push(vk),
            EventKind::KeyUp { vk, .. } if !remove(&mut self.keys, vk) => return,
            _ => {}
        }
        let _ = self.tx.send(Event { t_ms: self.start.elapsed().as_millis() as u64, kind });
    }
}

fn remove<T: PartialEq>(v: &mut Vec<T>, item: T) -> bool {
    let len = v.len();
    v.retain(|x| *x != item);
    v.len() < len
}

/// El desplazamiento va con signo en los 16 bits altos.
fn wheel_delta(mouse_data: u32) -> i32 {
    (mouse_data >> 16) as i16 as i32
}

/// Los clics en la propia app (por ejemplo, en Detener) no forman parte de la macro.
unsafe fn over_own_window(pt: POINT) -> bool {
    let mut pid = 0;
    GetWindowThreadProcessId(WindowFromPoint(pt), Some(&mut pid));
    pid == GetCurrentProcessId()
}

unsafe extern "system" fn mouse_proc(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let info = &*(lp.0 as *const MSLLHOOKSTRUCT);
        if info.dwExtraInfo != SYNTHETIC_TAG {
            let (x, y) = (info.pt.x, info.pt.y);
            let kind = match wp.0 as u32 {
                WM_MOUSEMOVE => Some(EventKind::MouseMove { x, y }),
                WM_LBUTTONDOWN => Some(EventKind::MouseDown { button: MouseButton::Left, x, y }),
                WM_LBUTTONUP => Some(EventKind::MouseUp { button: MouseButton::Left, x, y }),
                WM_RBUTTONDOWN => Some(EventKind::MouseDown { button: MouseButton::Right, x, y }),
                WM_RBUTTONUP => Some(EventKind::MouseUp { button: MouseButton::Right, x, y }),
                WM_MBUTTONDOWN => Some(EventKind::MouseDown { button: MouseButton::Middle, x, y }),
                WM_MBUTTONUP => Some(EventKind::MouseUp { button: MouseButton::Middle, x, y }),
                WM_MOUSEWHEEL => Some(EventKind::MouseWheel { delta: wheel_delta(info.mouseData), x, y }),
                _ => None,
            };
            let starts_here = matches!(kind, Some(EventKind::MouseDown { .. } | EventKind::MouseWheel { .. }));
            if let Some(kind) = kind.filter(|_| !(starts_here && over_own_window(info.pt))) {
                if let Some(s) = SINK.lock().unwrap().as_mut() {
                    s.push(kind);
                }
            }
        }
    }
    CallNextHookEx(None, code, wp, lp)
}

/// Compara también los modificadores: con Ctrl+R como atajo, la R suelta sí se graba.
fn is_hotkey(h: &Hotkey, vk: u32) -> bool {
    h.key == vk && h.ctrl == is_down(VK_CONTROL) && h.alt == is_down(VK_MENU) && h.shift == is_down(VK_SHIFT)
}

unsafe extern "system" fn keyboard_proc(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let info = &*(lp.0 as *const KBDLLHOOKSTRUCT);
        if info.dwExtraInfo != SYNTHETIC_TAG {
            if let Some(s) = SINK.lock().unwrap().as_mut() {
                let (vk, scan) = (info.vkCode as u16, info.scanCode as u16);
                let extended = info.flags.0 & LLKHF_EXTENDED.0 != 0;
                match wp.0 as u32 {
                    WM_KEYDOWN | WM_SYSKEYDOWN if s.hotkeys.iter().any(|h| is_hotkey(h, info.vkCode)) => {}
                    WM_KEYDOWN | WM_SYSKEYDOWN => s.push(EventKind::KeyDown { vk, scan, extended }),
                    WM_KEYUP | WM_SYSKEYUP => s.push(EventKind::KeyUp { vk, scan, extended }),
                    _ => {}
                }
            }
        }
    }
    CallNextHookEx(None, code, wp, lp)
}

/// Sesión de grabación: los hooks solo existen entre `start` y `stop`.
pub struct Capture {
    thread_id: u32,
    handle: JoinHandle<()>,
    rx: Receiver<Event>,
}

impl Capture {
    pub fn start(hotkeys: Vec<Hotkey>) -> Result<Capture, String> {
        let (tx, rx) = mpsc::channel();
        *SINK.lock().unwrap() = Some(Sink { tx, start: Instant::now(), hotkeys, buttons: vec![], keys: vec![] });
        let (ready_tx, ready_rx) = mpsc::channel();
        let handle = thread::spawn(move || unsafe {
            let mut msg = MSG::default();
            let _ = PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE);
            let module = GetModuleHandleW(None).ok().map(|m| HINSTANCE(m.0));
            let mouse = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), module, 0);
            let keyboard = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), module, 0);
            match (mouse, keyboard) {
                (Ok(m), Ok(k)) => {
                    let _ = ready_tx.send(Ok(GetCurrentThreadId()));
                    while GetMessageW(&mut msg, None, 0, 0).as_bool() {}
                    let _ = UnhookWindowsHookEx(m);
                    let _ = UnhookWindowsHookEx(k);
                }
                (m, k) => {
                    let err = format!("No se pudo iniciar la captura: {:?} {:?}", m.as_ref().err(), k.as_ref().err());
                    if let Ok(m) = m {
                        let _ = UnhookWindowsHookEx(m);
                    }
                    if let Ok(k) = k {
                        let _ = UnhookWindowsHookEx(k);
                    }
                    let _ = ready_tx.send(Err(err));
                }
            }
        });
        match ready_rx.recv().unwrap_or_else(|_| Err("El hilo de captura terminó".into())) {
            Ok(thread_id) => Ok(Capture { thread_id, handle, rx }),
            Err(e) => {
                *SINK.lock().unwrap() = None;
                let _ = handle.join();
                Err(e)
            }
        }
    }
}

impl RecordingSession for Capture {
    fn stop(self: Box<Self>) -> Vec<Event> {
        unsafe {
            let _ = PostThreadMessageW(self.thread_id, WM_QUIT, WPARAM(0), LPARAM(0));
        }
        let _ = self.handle.join();
        *SINK.lock().unwrap() = None;
        self.rx.try_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::wheel_delta;

    #[test]
    fn wheel_delta_keeps_direction() {
        assert_eq!(wheel_delta(0x0078_0000), 120);
        assert_eq!(wheel_delta(0xFF88_0000), -120);
    }
}
