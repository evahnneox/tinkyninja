use std::fs;
use std::path::{Path, PathBuf};

use crate::application::ports::{Entry, MacroRepository};
use crate::domain::macros::{validate, Macro};

/// Nombre de archivo seguro a partir del nombre de la macro.
pub fn file_name(name: &str) -> String {
    let clean: String = name
        .trim()
        .chars()
        .map(|c| if c.is_alphanumeric() || " -_".contains(c) { c } else { '_' })
        .collect();
    let clean = clean.trim();
    // Windows reserva estos nombres aunque lleven extensión: escribir en ellos perdería la macro.
    let upper = clean.to_uppercase();
    let numbered = upper.strip_prefix("COM").or(upper.strip_prefix("LPT")).is_some_and(|n| n.chars().count() == 1);
    if numbered || ["CON", "PRN", "AUX", "NUL"].contains(&upper.as_str()) {
        return format!("_{clean}.json");
    }
    format!("{}.json", if clean.is_empty() { "macro" } else { clean })
}

fn write_json(path: &Path, m: &Macro) -> Result<(), String> {
    let json = serde_json::to_string(m).map_err(|e| e.to_string())?;
    // Escribir aparte y renombrar: un corte a mitad no deja un archivo roto.
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| format!("No se pudo guardar: {e}"))?;
    fs::rename(&tmp, path).map_err(|e| format!("No se pudo guardar: {e}"))
}

/// Cada macro es un archivo JSON dentro de la carpeta elegida.
pub struct JsonMacros;

impl MacroRepository for JsonMacros {
    fn save(&self, dir: &Path, m: &Macro) -> Result<PathBuf, String> {
        fs::create_dir_all(dir).map_err(|e| format!("No se pudo crear la carpeta: {e}"))?;
        let path = dir.join(file_name(&m.name));
        if path.exists() {
            return Err(format!("Ya existe una macro llamada \"{}\"", m.name.trim()));
        }
        write_json(&path, m)?;
        Ok(path)
    }

    fn load(&self, path: &Path) -> Result<Macro, String> {
        let text = fs::read_to_string(path).map_err(|e| format!("No se pudo leer: {e}"))?;
        let m: Macro = serde_json::from_str(&text).map_err(|e| format!("Archivo de macro no válido: {e}"))?;
        validate(m)
    }

    fn rename(&self, path: &Path, new_name: &str) -> Result<PathBuf, String> {
        let mut m = self.load(path)?;
        m.name = new_name.trim().to_string();
        let new_path = path.with_file_name(file_name(&m.name));
        // En Windows «Foo» y «foo» son el mismo archivo.
        let same_file = new_path.to_string_lossy().to_lowercase() == path.to_string_lossy().to_lowercase();
        if !same_file && new_path.exists() {
            return Err(format!("Ya existe una macro llamada \"{}\"", m.name));
        }
        write_json(&new_path, &m)?;
        if !same_file {
            fs::remove_file(path).map_err(|e| e.to_string())?;
        }
        Ok(new_path)
    }

    fn delete(&self, path: &Path) -> Result<(), String> {
        fs::remove_file(path).map_err(|e| format!("No se pudo eliminar: {e}"))
    }

    /// shortcut: lee cada macro entera para mostrar sus datos; con bibliotecas de cientos de macros grandes conviene guardar un índice.
    fn list(&self, dir: &Path) -> Vec<Entry> {
        let mut v: Vec<Entry> = fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "json"))
            .filter_map(|path| {
                let m = self.load(&path).ok()?;
                Some(Entry { name: m.name, duration_ms: m.duration_ms, events: m.events.len(), path })
            })
            .collect();
        v.sort_by_key(|e| e.name.to_lowercase());
        v
    }
}
