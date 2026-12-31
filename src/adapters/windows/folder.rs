use std::path::{Path, PathBuf};
use std::thread;
use windows::core::{Result, HSTRING};
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;

use crate::application::ports::FolderPicker;

/// Ventana de Windows para elegir carpeta.
pub struct WindowsFolderPicker;

impl FolderPicker for WindowsFolderPicker {
    fn pick(&self, current: &Path, done: Box<dyn FnOnce(PathBuf) + Send>) {
        let current = HSTRING::from(current);
        // En su propio hilo: la interfaz y la parada de emergencia siguen respondiendo.
        thread::spawn(move || unsafe {
            if CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_err() {
                return;
            }
            if let Ok(dir) = choose(&current) {
                done(dir);
            }
            CoUninitialize();
        });
    }
}

/// Cancelar también llega como error.
unsafe fn choose(current: &HSTRING) -> Result<PathBuf> {
    let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
    dialog.SetOptions(dialog.GetOptions()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)?;
    // La carpeta no existe hasta que se guarda la primera macro.
    if let Ok(folder) = SHCreateItemFromParsingName::<_, _, IShellItem>(current, None) {
        dialog.SetFolder(&folder)?;
    }
    dialog.Show(None)?;
    let name = dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
    let path = name.to_string();
    CoTaskMemFree(Some(name.0 as *const _));
    Ok(PathBuf::from(path?))
}
