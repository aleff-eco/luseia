use std::path::Path;

pub use imp::{desinstalar, instalada, instalar};

#[cfg(windows)]
mod imp {
    use super::path_usuario;
    use std::path::{Path, PathBuf};

    const ORIGEN: &str = "luse-cli.exe";
    const LEGADO: &str = "luse.com";

    fn carpeta_bin(dir: &Path) -> PathBuf {
        dir.join("bin")
    }

    fn destino(dir: &Path) -> PathBuf {
        carpeta_bin(dir).join("luse.exe")
    }

    pub fn instalada(dir: &Path) -> bool {
        destino(dir).is_file()
    }

    pub fn instalar(dir: &Path) -> bool {
        quitar_legado(dir);
        std::fs::create_dir_all(carpeta_bin(dir)).is_ok()
            && std::fs::copy(dir.join(ORIGEN), destino(dir)).is_ok()
            && path_usuario(&carpeta_bin(dir), true)
    }

    pub fn desinstalar(dir: &Path) {
        quitar_legado(dir);
        let _ = std::fs::remove_file(destino(dir));
        let _ = std::fs::remove_dir(carpeta_bin(dir));
        path_usuario(&carpeta_bin(dir), false);
    }

    fn quitar_legado(dir: &Path) {
        let _ = std::fs::remove_file(dir.join(LEGADO));
        path_usuario(dir, false);
    }
}

#[cfg(not(windows))]
mod imp {
    use std::path::{Path, PathBuf};

    fn enlace() -> PathBuf {
        crate::rutas::home().join(".local").join("bin").join("luse")
    }

    fn origen(dir: &Path) -> PathBuf {
        dir.join("luse-cli")
    }

    pub fn instalada(dir: &Path) -> bool {
        std::fs::read_link(enlace()).is_ok_and(|destino| destino == origen(dir)) && origen(dir).is_file()
    }

    pub fn instalar(dir: &Path) -> bool {
        let enlace = enlace();
        if !origen(dir).is_file() || enlace.parent().is_none_or(|carpeta| std::fs::create_dir_all(carpeta).is_err()) {
            return false;
        }
        let temporal = enlace.with_extension(format!("{}.tmp", std::process::id()));
        let _ = std::fs::remove_file(&temporal);
        let ok = std::os::unix::fs::symlink(origen(dir), &temporal).is_ok() && std::fs::rename(&temporal, &enlace).is_ok();
        if !ok {
            let _ = std::fs::remove_file(&temporal);
        }
        ok
    }

    pub fn desinstalar(dir: &Path) {
        if std::fs::read_link(enlace()).is_ok_and(|destino| destino == origen(dir)) {
            let _ = std::fs::remove_file(enlace());
        }
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
fn sin_entrada(path: &str, dir: &Path) -> Vec<String> {
    let objetivo = dir.to_string_lossy().trim_end_matches('\\').to_lowercase();
    path.split(';')
        .filter(|p| !p.is_empty() && p.trim_end_matches('\\').to_lowercase() != objetivo)
        .map(str::to_string)
        .collect()
}

#[cfg(windows)]
fn path_usuario(dir: &Path, agregar: bool) -> bool {
    use windows_sys::Win32::Foundation::ERROR_FILE_NOT_FOUND;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegGetValueW, RegOpenKeyExW, RegSetValueExW, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_EXPAND_SZ,
        RRF_NOEXPAND, RRF_RT_REG_EXPAND_SZ, RRF_RT_REG_SZ,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE};
    let ancho = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let (clave, valor) = (ancho("Environment"), ancho("Path"));
    let filtro = RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ | RRF_NOEXPAND;
    let mut hkey = std::ptr::null_mut();
    if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, clave.as_ptr(), 0, KEY_READ | KEY_WRITE, &mut hkey) } != 0 {
        return false;
    }
    let mut tipo = REG_EXPAND_SZ;
    let mut tam = 0u32;
    let leido = unsafe { RegGetValueW(hkey, std::ptr::null(), valor.as_ptr(), filtro, &mut tipo, std::ptr::null_mut(), &mut tam) };
    let actual = match leido {
        0 => {
            let mut buf = vec![0u16; tam as usize / 2 + 1];
            let r = unsafe { RegGetValueW(hkey, std::ptr::null(), valor.as_ptr(), filtro, &mut tipo, buf.as_mut_ptr().cast(), &mut tam) };
            (r == 0).then(|| String::from_utf16_lossy(&buf[..buf.iter().position(|&c| c == 0).unwrap_or(buf.len())]))
        }
        ERROR_FILE_NOT_FOUND => {
            tipo = REG_EXPAND_SZ;
            Some(String::new())
        }
        _ => None,
    };
    let Some(actual) = actual else {
        unsafe { RegCloseKey(hkey) };
        return false;
    };
    let mut partes = sin_entrada(&actual, dir);
    if agregar {
        partes.push(dir.to_string_lossy().into_owned());
    }
    let nuevo = partes.join(";");
    let cambia = nuevo != actual;
    let ok = !cambia || {
        let datos = ancho(&nuevo);
        unsafe { RegSetValueExW(hkey, valor.as_ptr(), 0, tipo, datos.as_ptr().cast(), (datos.len() * 2) as u32) == 0 }
    };
    unsafe { RegCloseKey(hkey) };
    if ok && cambia {
        let entorno = ancho("Environment");
        unsafe {
            SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, 0, entorno.as_ptr() as isize, SMTO_ABORTIFHUNG, 5000, std::ptr::null_mut())
        };
    }
    ok
}

#[cfg(test)]
mod pruebas {
    use super::sin_entrada;
    use std::path::Path;

    #[test]
    fn quita_la_carpeta_sin_tocar_las_demas() {
        let path = r"C:\Windows;C:\Users\a\AppData\Local\LUSE\;;C:\tools";
        assert_eq!(sin_entrada(path, Path::new(r"c:\users\a\appdata\local\luse")), [r"C:\Windows", r"C:\tools"]);
        assert_eq!(sin_entrada("", Path::new(r"C:\x")), Vec::<String>::new());
    }
}
