use std::fs;
use std::path::{Path, PathBuf};

use super::events::{Macro, FORMAT_VERSION};

pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub duration_ms: u64,
    pub events: usize,
}

/// Nombre de archivo seguro a partir del nombre de la macro.
pub fn file_name(name: &str) -> String {
    let clean: String = name
        .trim()
        .chars()
        .map(|c| if c.is_alphanumeric() || " -_".contains(c) { c } else { '_' })
        .collect();
    let clean = clean.trim();
    format!("{}.json", if clean.is_empty() { "macro" } else { clean })
}

/// Comprueba la versión y la coherencia; aquí irán las migraciones de versiones antiguas.
pub fn validate(mut m: Macro) -> Result<Macro, String> {
    match m.format_version {
        1 => {}
        v if v > FORMAT_VERSION => return Err(format!("La macro usa el formato v{v}, más nuevo que esta versión de la app")),
        v => return Err(format!("Versión de formato desconocida: {v}")),
    }
    if m.events.windows(2).any(|w| w[1].t_ms < w[0].t_ms) {
        return Err("Los eventos no están en orden temporal".into());
    }
    m.duration_ms = m.events.last().map(|e| e.t_ms).unwrap_or(0);
    Ok(m)
}

fn write_json(path: &Path, m: &Macro) -> Result<(), String> {
    let json = serde_json::to_string(m).map_err(|e| e.to_string())?;
    // Escribir aparte y renombrar: un corte a mitad no deja un archivo roto.
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| format!("No se pudo guardar: {e}"))?;
    fs::rename(&tmp, path).map_err(|e| format!("No se pudo guardar: {e}"))
}

/// Guarda sin sobrescribir: si ya hay una macro con ese nombre, devuelve error.
pub fn save(dir: &Path, m: &Macro) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|e| format!("No se pudo crear la carpeta: {e}"))?;
    let path = dir.join(file_name(&m.name));
    if path.exists() {
        return Err(format!("Ya existe una macro llamada \"{}\"", m.name.trim()));
    }
    write_json(&path, m)?;
    Ok(path)
}

pub fn load(path: &Path) -> Result<Macro, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("No se pudo leer: {e}"))?;
    let m: Macro = serde_json::from_str(&text).map_err(|e| format!("Archivo de macro no válido: {e}"))?;
    validate(m)
}

pub fn rename(path: &Path, new_name: &str) -> Result<PathBuf, String> {
    let mut m = load(path)?;
    m.name = new_name.trim().to_string();
    let new_path = path.with_file_name(file_name(&m.name));
    if new_path != path && new_path.exists() {
        return Err(format!("Ya existe una macro llamada \"{}\"", m.name));
    }
    write_json(&new_path, &m)?;
    if new_path != path {
        fs::remove_file(path).map_err(|e| e.to_string())?;
    }
    Ok(new_path)
}

pub fn delete(path: &Path) -> Result<(), String> {
    fs::remove_file(path).map_err(|e| format!("No se pudo eliminar: {e}"))
}

/// shortcut: lee cada macro entera para mostrar sus datos; con bibliotecas de cientos de macros grandes conviene guardar un índice.
pub fn list(dir: &Path) -> Vec<Entry> {
    let mut v: Vec<Entry> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .filter_map(|path| {
            let m = load(&path).ok()?;
            Some(Entry { name: m.name, duration_ms: m.duration_ms, events: m.events.len(), path })
        })
        .collect();
    v.sort_by_key(|e| e.name.to_lowercase());
    v
}
