//! Incrusta assets/icon.ico como icono del .exe.

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/app.rc");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("gnu") {
        // shortcut: solo el toolchain GNU (windres); con MSVC habría que usar rc.exe o el crate winresource.
        println!("cargo:warning=Icono del .exe omitido: solo se incrusta con el toolchain GNU");
        return;
    }
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("app.res");
    let status = std::process::Command::new("windres")
        .args(["assets/app.rc", "-O", "coff", "-o"])
        .arg(&out)
        .status()
        .expect("no se encontró windres (viene con MinGW/WinLibs)");
    assert!(status.success(), "windres falló");
    println!("cargo:rustc-link-arg-bins={}", out.display());
}
