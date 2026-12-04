#[cfg(windows)]
mod imp {
    use crate::rutas;
    use serde_json::json;
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    use windows_sys::Win32::System::Power::{
        GetSystemPowerStatus, SetThreadExecutionState, ES_CONTINUOUS, ES_SYSTEM_REQUIRED, SYSTEM_POWER_STATUS,
    };

    fn powercfg(args: &[&str]) -> Option<String> {
        let s = Command::new("powercfg").args(args).creation_flags(0x0800_0000).output().ok()?;
        s.status.success().then(|| String::from_utf8_lossy(&s.stdout).into_owned())
    }

    fn tapa_actual() -> Option<(u32, u32)> {
        let texto = powercfg(&["/q", "SCHEME_CURRENT", "SUB_BUTTONS", "LIDACTION"])?;
        let v: Vec<u32> = texto
            .split_whitespace()
            .filter_map(|t| t.strip_prefix("0x"))
            .filter_map(|h| u32::from_str_radix(h, 16).ok())
            .collect();
        (v.len() >= 2).then(|| (v[v.len() - 2], v[v.len() - 1]))
    }

    fn fijar_tapa(ac: u32, dc: u32) -> bool {
        let (ac, dc) = (ac.to_string(), dc.to_string());
        powercfg(&["/setacvalueindex", "SCHEME_CURRENT", "SUB_BUTTONS", "LIDACTION", &ac]).is_some()
            && powercfg(&["/setdcvalueindex", "SCHEME_CURRENT", "SUB_BUTTONS", "LIDACTION", &dc]).is_some()
            && powercfg(&["/setactive", "SCHEME_CURRENT"]).is_some()
    }

    pub fn activo() -> bool {
        rutas::tapa().exists()
    }

    pub fn activar() -> Result<(), String> {
        if activo() {
            return Ok(());
        }
        let (ac, dc) = tapa_actual().ok_or("powercfg no respondió")?;
        rutas::guardar(&rutas::tapa(), &json!({"ac": ac, "dc": dc})).map_err(|e| e.to_string())?;
        if fijar_tapa(0, 0) && tapa_actual() == Some((0, 0)) {
            Ok(())
        } else {
            desactivar();
            Err("Windows no permitió cambiar la acción de la tapa".into())
        }
    }

    pub fn desactivar() {
        let Some(v) = rutas::leer(&rutas::tapa()) else { return };
        let valor = |k: &str| v[k].as_u64().unwrap_or(1) as u32;
        if fijar_tapa(valor("ac"), valor("dc")) {
            let _ = std::fs::remove_file(rutas::tapa());
        }
    }

    pub fn bateria() -> Option<(u8, bool)> {
        let mut s: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
        if unsafe { GetSystemPowerStatus(&mut s) } == 0 || s.BatteryFlag & 128 != 0 || s.BatteryLifePercent > 100 {
            return None;
        }
        Some((s.BatteryLifePercent, s.ACLineStatus == 1))
    }

    pub fn mantener_despierto(si: bool) {
        let flags = if si { ES_CONTINUOUS | ES_SYSTEM_REQUIRED } else { ES_CONTINUOUS };
        unsafe { SetThreadExecutionState(flags) };
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn activo() -> bool {
        false
    }

    pub fn activar() -> Result<(), String> {
        Err("Close & Go en esta plataforma lo gestiona close-go".into())
    }

    pub fn desactivar() {}

    pub fn bateria() -> Option<(u8, bool)> {
        None
    }

    pub fn mantener_despierto(_si: bool) {}
}

pub use imp::{activar, activo, bateria, desactivar, mantener_despierto};
