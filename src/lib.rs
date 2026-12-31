//! Arquitectura hexagonal: `adapters` depende de `application`, y esta de `domain`; nunca al revés.
//! `main.rs` elige los adaptadores y los conecta a los puertos.

pub mod adapters;
pub mod application;
pub mod domain;
