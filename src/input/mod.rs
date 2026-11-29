pub mod hotkeys;
pub mod keyboard;
pub mod mouse;

use windows::Win32::UI::Input::KeyboardAndMouse::{SendInput, INPUT};

/// Marca en `dwExtraInfo` de las entradas que genera la app, para no grabarlas.
pub const SYNTHETIC_TAG: usize = 0x544E_4E4A;

fn send(inputs: &[INPUT]) {
    unsafe {
        SendInput(inputs, std::mem::size_of::<INPUT>() as i32);
    }
}
