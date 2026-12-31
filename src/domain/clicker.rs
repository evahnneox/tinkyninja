use serde::{Deserialize, Serialize};
use std::time::Duration;

use crate::domain::input::MouseButton;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum RunMode {
    Infinite,
    Count(u64),
    /// Segundos.
    Duration(u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Position {
    Current,
    Fixed { x: i32, y: i32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum ClickType {
    Single,
    Double,
    /// Mantener el botón pulsado estos milisegundos.
    Hold(u64),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClickerConfig {
    pub button: MouseButton,
    pub hours: u64,
    pub minutes: u64,
    pub seconds: u64,
    pub millis: u64,
    pub mode: RunMode,
    pub position: Position,
    pub click: ClickType,
}

impl Default for ClickerConfig {
    fn default() -> Self {
        ClickerConfig {
            button: MouseButton::Left,
            hours: 0,
            minutes: 0,
            seconds: 0,
            millis: 100,
            mode: RunMode::Infinite,
            position: Position::Current,
            click: ClickType::Single,
        }
    }
}

pub const PRESETS_MS: [u64; 7] = [1, 10, 50, 100, 250, 500, 1000];

impl ClickerConfig {
    pub fn interval(&self) -> Duration {
        Duration::from_millis(
            self.hours
                .saturating_mul(3_600_000)
                .saturating_add(self.minutes.saturating_mul(60_000))
                .saturating_add(self.seconds.saturating_mul(1000))
                .saturating_add(self.millis),
        )
    }

    pub fn set_interval_ms(&mut self, ms: u64) {
        self.hours = ms / 3_600_000;
        self.minutes = ms / 60_000 % 60;
        self.seconds = ms / 1000 % 60;
        self.millis = ms % 1000;
    }

    pub fn validate(&self, min_interval_ms: u64) -> Result<(), String> {
        let interval = self.interval().as_millis() as u64;
        if interval < min_interval_ms.max(1) {
            return Err(format!("El intervalo mínimo permitido es {} ms", min_interval_ms.max(1)));
        }
        match self.mode {
            RunMode::Count(0) => return Err("La cantidad de clics debe ser al menos 1".into()),
            RunMode::Duration(0) => return Err("La duración debe ser al menos 1 segundo".into()),
            _ => {}
        }
        if let ClickType::Hold(ms) = self.click {
            if ms == 0 || ms >= interval {
                return Err("El tiempo de mantener debe ser mayor que 0 y menor que el intervalo".into());
            }
        }
        Ok(())
    }
}
