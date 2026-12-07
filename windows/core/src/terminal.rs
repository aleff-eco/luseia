use std::path::Path;

pub const ORIGEN: &str = "luse-cli.exe";
pub const DESTINO: &str = "luse.com";

pub fn instalada(dir: &Path) -> bool {
    dir.join(DESTINO).is_file()
}

pub fn instalar(dir: &Path) -> bool {
    std::fs::copy(dir.join(ORIGEN), dir.join(DESTINO)).is_ok() && path_usuario(dir, true)
}

pub fn desinstalar(dir: &Path) {
    let _ = std::fs::remove_file(dir.join(DESTINO));
    path_usuario(dir, false);
}

#[cfg(windows)]
fn path_usuario(dir: &Path, agregar: bool) -> bool {
    use std::os::windows::process::CommandExt;
    let guion = "$d = $env:LUSE_DIR.TrimEnd('\\'); \
        $l = @(([Environment]::GetEnvironmentVariable('Path', 'User') -split ';') | Where-Object { $_ -and $_.TrimEnd('\\') -ne $d }); \
        if ($env:LUSE_AGREGAR -eq '1') { $l += $d }; \
        [Environment]::SetEnvironmentVariable('Path', ($l -join ';'), 'User')";
    std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", guion])
        .env("LUSE_DIR", dir)
        .env("LUSE_AGREGAR", if agregar { "1" } else { "0" })
        .creation_flags(0x0800_0000)
        .status()
        .is_ok_and(|estado| estado.success())
}

#[cfg(not(windows))]
fn path_usuario(_dir: &Path, _agregar: bool) -> bool {
    false
}
