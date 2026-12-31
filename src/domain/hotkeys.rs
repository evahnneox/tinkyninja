use serde::{Deserialize, Serialize};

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
            Action::ToggleClicker => "Iniciar o detener el autoclicker",
            Action::StartRecording => "Grabar una macro",
            Action::Start => "Iniciar lo de la pestaña abierta",
            Action::Stop => "Detener",
            Action::TogglePause => "Pausar o reanudar la macro",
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

    /// Una letra o un número sin Ctrl ni Alt dejaría de poder escribirse en cualquier app.
    pub fn blocks_typing(&self) -> bool {
        matches!(self.key, 0x30..=0x39 | 0x41..=0x5A) && !self.ctrl && !self.alt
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
