use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Repeat {
    Times(u32),
    Infinite,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlaybackOptions {
    pub repeat: Repeat,
    pub speed: f32,
}

impl Default for PlaybackOptions {
    fn default() -> Self {
        PlaybackOptions { repeat: Repeat::Times(1), speed: 1.0 }
    }
}

impl PlaybackOptions {
    pub fn validate(&self) -> Result<(), String> {
        if !(0.1..=10.0).contains(&self.speed) {
            return Err("La velocidad debe estar entre 0.1x y 10x".into());
        }
        if self.repeat == Repeat::Times(0) {
            return Err("Las repeticiones deben ser al menos 1".into());
        }
        Ok(())
    }
}
