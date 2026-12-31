use windows::Win32::Foundation::POINT;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use super::{send, SYNTHETIC_TAG};
use crate::domain::input::MouseButton;

fn input(flags: MOUSE_EVENT_FLAGS, dx: i32, dy: i32, data: u32) -> INPUT {
    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx,
                dy,
                mouseData: data,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: SYNTHETIC_TAG,
            },
        },
    }
}

fn button_input(b: MouseButton, down: bool) -> INPUT {
    // SendInput habla de botones físicos: con el ratón configurado para zurdos hay que cruzarlos.
    let swapped = unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0;
    let b = match b {
        MouseButton::Left if swapped => MouseButton::Right,
        MouseButton::Right if swapped => MouseButton::Left,
        b => b,
    };
    let flags = match (b, down) {
        (MouseButton::Left, true) => MOUSEEVENTF_LEFTDOWN,
        (MouseButton::Left, false) => MOUSEEVENTF_LEFTUP,
        (MouseButton::Right, true) => MOUSEEVENTF_RIGHTDOWN,
        (MouseButton::Right, false) => MOUSEEVENTF_RIGHTUP,
        (MouseButton::Middle, true) => MOUSEEVENTF_MIDDLEDOWN,
        (MouseButton::Middle, false) => MOUSEEVENTF_MIDDLEUP,
    };
    input(flags, 0, 0, 0)
}

pub fn button(b: MouseButton, down: bool) {
    send(&[button_input(b, down)]);
}

pub fn click(b: MouseButton) {
    send(&[button_input(b, true), button_input(b, false)]);
}

/// La API guarda el desplazamiento con signo en un campo `u32`.
pub fn scroll(delta: i32) {
    send(&[input(MOUSEEVENTF_WHEEL, 0, 0, delta as u32)]);
}

/// Mueve el cursor a coordenadas de pantalla (escritorio virtual, varios monitores).
pub fn move_to(x: i32, y: i32) {
    let (vx, vy, vw, vh) = unsafe {
        (
            GetSystemMetrics(SM_XVIRTUALSCREEN),
            GetSystemMetrics(SM_YVIRTUALSCREEN),
            GetSystemMetrics(SM_CXVIRTUALSCREEN),
            GetSystemMetrics(SM_CYVIRTUALSCREEN),
        )
    };
    let norm = |v: i32, origin: i32, size: i32| ((v - origin) as i64 * 65535 / (size - 1).max(1) as i64) as i32;
    send(&[input(
        MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK,
        norm(x, vx, vw),
        norm(y, vy, vh),
        0,
    )]);
}

pub fn cursor_pos() -> (i32, i32) {
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    (p.x, p.y)
}
