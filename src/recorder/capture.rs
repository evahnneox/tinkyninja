use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Mutex;
use std::thread::{self, JoinHandle};
use std::time::Instant;
use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::*;

use super::events::{Event, EventKind};
use crate::input::mouse::MouseButton;
use crate::input::SYNTHETIC_TAG;

struct Sink {
    tx: Sender<Event>,
    start: Instant,
    ignore_vks: Vec<u32>,
}

// Los hooks de Windows son funciones libres: el destino de los eventos va en un global.
static SINK: Mutex<Option<Sink>> = Mutex::new(None);

fn push(kind: EventKind) {
    if let Some(s) = SINK.lock().unwrap().as_ref() {
        let _ = s.tx.send(Event { t_ms: s.start.elapsed().as_millis() as u64, kind });
    }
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
                _ => None,
            };
            if let Some(k) = kind {
                push(k);
            }
        }
    }
    CallNextHookEx(None, code, wp, lp)
}

unsafe extern "system" fn keyboard_proc(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let info = &*(lp.0 as *const KBDLLHOOKSTRUCT);
        let ignored = SINK.lock().unwrap().as_ref().is_some_and(|s| s.ignore_vks.contains(&info.vkCode));
        if info.dwExtraInfo != SYNTHETIC_TAG && !ignored {
            let (vk, scan) = (info.vkCode as u16, info.scanCode as u16);
            let extended = info.flags.0 & LLKHF_EXTENDED.0 != 0;
            match wp.0 as u32 {
                WM_KEYDOWN | WM_SYSKEYDOWN => push(EventKind::KeyDown { vk, scan, extended }),
                WM_KEYUP | WM_SYSKEYUP => push(EventKind::KeyUp { vk, scan, extended }),
                _ => {}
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
    /// `ignore_vks`: teclas de las hotkeys, para no grabar la pulsación que detiene la grabación.
    pub fn start(ignore_vks: Vec<u32>) -> Result<Capture, String> {
        let (tx, rx) = mpsc::channel();
        *SINK.lock().unwrap() = Some(Sink { tx, start: Instant::now(), ignore_vks });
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

    pub fn stop(self) -> Vec<Event> {
        unsafe {
            let _ = PostThreadMessageW(self.thread_id, WM_QUIT, WPARAM(0), LPARAM(0));
        }
        let _ = self.handle.join();
        *SINK.lock().unwrap() = None;
        self.rx.try_iter().collect()
    }
}
