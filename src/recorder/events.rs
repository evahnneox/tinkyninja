use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::input::mouse::MouseButton;

/// Versión actual del formato JSON de las macros.
pub const FORMAT_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EventKind {
    MouseMove { x: i32, y: i32 },
    MouseDown { button: MouseButton, x: i32, y: i32 },
    MouseUp { button: MouseButton, x: i32, y: i32 },
    KeyDown { vk: u16, scan: u16, extended: bool },
    KeyUp { vk: u16, scan: u16, extended: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Event {
    /// Milisegundos desde el inicio de la grabación.
    pub t_ms: u64,
    #[serde(flatten)]
    pub kind: EventKind,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Macro {
    pub format_version: u32,
    pub name: String,
    /// Segundos Unix.
    pub created_at: u64,
    pub duration_ms: u64,
    pub events: Vec<Event>,
}

impl Macro {
    pub fn new(name: impl Into<String>, events: Vec<Event>) -> Self {
        Macro {
            format_version: FORMAT_VERSION,
            name: name.into(),
            created_at: SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0),
            duration_ms: events.last().map(|e| e.t_ms).unwrap_or(0),
            events,
        }
    }
}
