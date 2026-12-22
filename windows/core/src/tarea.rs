#[cfg(windows)]
pub fn limpiar() {
    use std::os::windows::process::CommandExt;
    let registro = crate::rutas::cache().join("tarea.json");
    if std::fs::remove_file(registro).is_ok() {
        let _ = std::process::Command::new("schtasks")
            .args(["/Delete", "/TN", "LUSE\\Fresh Start", "/F"])
            .creation_flags(0x0800_0000)
            .output();
    }
}

#[cfg(not(windows))]
pub fn limpiar() {}
