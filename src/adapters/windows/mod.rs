mod capture;
mod folder;
mod hotkeys;
mod keyboard;
mod mouse;

pub use folder::WindowsFolderPicker;

use std::any::Any;
use windows::Win32::UI::Input::KeyboardAndMouse::{SendInput, INPUT};

use crate::application::ports::{GlobalHotkeys, InputDevice, InputRecorder, RecordingSession};
use crate::domain::hotkeys::{Action, Hotkey};
use crate::domain::input::MouseButton;

/// Marca en `dwExtraInfo` de las entradas que genera la app, para no grabarlas.
const SYNTHETIC_TAG: usize = 0x544E_4E4A;

fn send(inputs: &[INPUT]) {
    unsafe {
        SendInput(inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

/// Sube la precisión del temporizador de Windows a 1 ms solo mientras existe.
struct TimerResolution;

impl TimerResolution {
    fn new() -> Self {
        unsafe { windows::Win32::Media::timeBeginPeriod(1) };
        TimerResolution
    }
}

impl Drop for TimerResolution {
    fn drop(&mut self) {
        unsafe { windows::Win32::Media::timeEndPeriod(1) };
    }
}

/// Implementa los puertos de entrada con la API de Windows.
pub struct WindowsInput;

impl InputDevice for WindowsInput {
    fn move_to(&self, x: i32, y: i32) {
        mouse::move_to(x, y);
    }

    fn button(&self, b: MouseButton, down: bool) {
        mouse::button(b, down);
    }

    fn click(&self, b: MouseButton) {
        mouse::click(b);
    }

    fn scroll(&self, delta: i32) {
        mouse::scroll(delta);
    }

    fn key(&self, vk: u16, scan: u16, extended: bool, down: bool) {
        keyboard::key(vk, scan, extended, down);
    }

    fn cursor_pos(&self) -> (i32, i32) {
        mouse::cursor_pos()
    }

    fn precise_timing(&self) -> Box<dyn Any> {
        Box::new(TimerResolution::new())
    }
}

impl InputRecorder for WindowsInput {
    fn start(&self, hotkeys: Vec<Hotkey>) -> Result<Box<dyn RecordingSession>, String> {
        Ok(Box::new(capture::Capture::start(hotkeys)?))
    }
}

impl GlobalHotkeys for WindowsInput {
    fn register(
        &self,
        bindings: Vec<(Action, Hotkey)>,
        on_action: Box<dyn Fn(Action) + Send>,
    ) -> (Box<dyn Any>, Vec<Action>) {
        let (listener, failed) = hotkeys::HotkeyListener::start(bindings, on_action);
        (Box::new(listener), failed)
    }

    fn pressed(&self) -> Option<Hotkey> {
        hotkeys::pressed()
    }
}
