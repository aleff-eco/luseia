#[cfg(windows)]
mod imp {
    use crate::rutas;
    use serde_json::json;
    use std::ffi::c_void;
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    use std::sync::atomic::{AtomicIsize, Ordering};
    use windows_sys::core::GUID;
    use windows_sys::Win32::System::Power::{
        GetPwrCapabilities, GetSystemPowerStatus, PowerSettingRegisterNotification, PowerSettingUnregisterNotification,
        SetThreadExecutionState, DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS, ES_CONTINUOUS, ES_SYSTEM_REQUIRED, POWERBROADCAST_SETTING,
        SYSTEM_POWER_CAPABILITIES, SYSTEM_POWER_STATUS,
    };
    use windows_sys::Win32::Devices::Display::{
        GetDisplayConfigBufferSizes, QueryDisplayConfig, DISPLAYCONFIG_MODE_INFO, DISPLAYCONFIG_PATH_INFO, QDC_ONLY_ACTIVE_PATHS,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW;

    const TAPA: GUID = GUID::from_u128(0xba3e0f4d_b817_4094_a2d1_d56379e6a0f3);
    const DEVICE_NOTIFY_CALLBACK: u32 = 2;
    const PBT_POWERSETTINGCHANGE: u32 = 0x8013;
    static AVISO: AtomicIsize = AtomicIsize::new(0);

    fn pantalla_externa() -> bool {
        unsafe {
            let (mut rutas, mut modos) = (0u32, 0u32);
            if GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut rutas, &mut modos) != 0 {
                return true;
            }
            let mut r: Vec<DISPLAYCONFIG_PATH_INFO> = vec![std::mem::zeroed(); rutas as usize];
            let mut m: Vec<DISPLAYCONFIG_MODE_INFO> = vec![std::mem::zeroed(); modos as usize];
            let ok = QueryDisplayConfig(
                QDC_ONLY_ACTIVE_PATHS,
                &mut rutas,
                r.as_mut_ptr(),
                &mut modos,
                m.as_mut_ptr(),
                std::ptr::null_mut(),
            );
            if ok != 0 {
                return true;
            }
            r.truncate(rutas as usize);
            r.iter().any(|p| !matches!(p.targetInfo.outputTechnology as u32, 0x8000_0000 | 11 | 13))
        }
    }

    unsafe extern "system" fn tapa_cambio(_contexto: *const c_void, tipo: u32, ajuste: *const c_void) -> u32 {
        if tipo != PBT_POWERSETTINGCHANGE || ajuste.is_null() {
            return 0;
        }
        let a = &*(ajuste as *const POWERBROADCAST_SETTING);
        let es_tapa = a.PowerSetting.data1 == TAPA.data1
            && a.PowerSetting.data2 == TAPA.data2
            && a.PowerSetting.data3 == TAPA.data3
            && a.PowerSetting.data4 == TAPA.data4;
        if es_tapa && a.DataLength >= 1 && a.Data[0] == 0 && !pantalla_externa() {
            PostMessageW(0xffff as _, 0x0112, 0xF170, 2);
        }
        0
    }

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

    pub fn disponible() -> bool {
        let mut capacidades: SYSTEM_POWER_CAPABILITIES = unsafe { std::mem::zeroed() };
        let leido = unsafe { GetPwrCapabilities(&mut capacidades) };
        leido != 0 && capacidades.LidPresent != 0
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
        let previo = AVISO.swap(0, Ordering::SeqCst);
        if previo != 0 {
            unsafe { PowerSettingUnregisterNotification(previo as _) };
        }
        if si {
            let parametros = Box::leak(Box::new(DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS {
                Callback: Some(tapa_cambio),
                Context: std::ptr::null_mut(),
            }));
            let mut registro = unsafe { std::mem::zeroed() };
            let r = unsafe {
                PowerSettingRegisterNotification(&TAPA, DEVICE_NOTIFY_CALLBACK, parametros as *mut _ as _, &mut registro)
            };
            if r == 0 {
                AVISO.store(registro as isize, Ordering::SeqCst);
            }
        }
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use crate::rutas;
    use serde_json::json;
    use std::process::{Child, Command, Stdio};
    use std::sync::{Mutex, PoisonError};

    const PMSET: &str = "/usr/bin/pmset";
    static CAFEINA: Mutex<Option<Child>> = Mutex::new(None);

    fn salida(programa: &str, args: &[&str]) -> Option<String> {
        let s = Command::new(programa).args(args).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
        s.status.success().then(|| String::from_utf8_lossy(&s.stdout).into_owned())
    }

    fn sueno_desactivado() -> Option<bool> {
        let texto = salida(PMSET, &["-g"])?;
        Some(texto.lines().any(|l| {
            let mut partes = l.split_whitespace();
            partes.next() == Some("SleepDisabled") && partes.next() == Some("1")
        }))
    }

    fn fijar(valor: &str) -> bool {
        Command::new("/usr/bin/sudo")
            .args(["-n", PMSET, "disablesleep", valor])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    }

    fn regla(usuario: &str) -> String {
        format!("{usuario} ALL=(root) NOPASSWD: {PMSET} disablesleep 1, {PMSET} disablesleep 0")
    }

    fn pedir_permiso() -> Result<(), String> {
        let usuario = salida("/usr/bin/id", &["-un"]).map(|u| u.trim().to_string()).filter(|u| !u.is_empty() && u.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c)));
        let usuario = usuario.ok_or("no se pudo leer el usuario")?;
        let guion = format!(
            "t=$(/usr/bin/mktemp /tmp/luse.XXXXXX) && printf '%s\\n' '{}' > \"$t\" && /usr/sbin/visudo -cf \"$t\" && /usr/bin/install -m 0440 -o root -g wheel \"$t\" /etc/sudoers.d/luse; r=$?; rm -f \"$t\"; exit $r",
            regla(&usuario)
        );
        let aviso = if crate::avisos::es_espanol() {
            "LUSE necesita permiso una sola vez para que el Mac no se duerma con la tapa cerrada."
        } else {
            "LUSE needs permission once to keep your Mac awake with the lid closed."
        };
        let escapar = |t: &str| t.replace('\\', "\\\\").replace('"', "\\\"");
        let apple = format!("do shell script \"{}\" with prompt \"{}\" with administrator privileges", escapar(&guion), escapar(aviso));
        salida("/usr/bin/osascript", &["-e", &apple]).map(|_| ()).ok_or_else(|| "macOS no dio permiso".into())
    }

    pub fn activo() -> bool {
        rutas::tapa().exists()
    }

    pub fn disponible() -> bool {
        salida("/usr/sbin/ioreg", &["-r", "-k", "AppleClamshellState", "-d", "1"]).is_some_and(|t| t.contains("AppleClamshellState"))
    }

    pub fn activar() -> Result<(), String> {
        if activo() {
            return Ok(());
        }
        let previo = sueno_desactivado().ok_or("pmset no respondió")?;
        rutas::guardar(&rutas::tapa(), &json!({"sleepDisabled": previo})).map_err(|e| e.to_string())?;
        if fijar("1") || (pedir_permiso().is_ok() && fijar("1")) {
            Ok(())
        } else {
            let _ = std::fs::remove_file(rutas::tapa());
            Err("macOS no permitió mantener el Mac despierto".into())
        }
    }

    pub fn desactivar() {
        let Some(v) = rutas::leer(&rutas::tapa()) else { return };
        if v["sleepDisabled"].as_bool() == Some(true) || fijar("0") || sueno_desactivado() == Some(false) {
            let _ = std::fs::remove_file(rutas::tapa());
        }
    }

    pub fn bateria() -> Option<(u8, bool)> {
        let texto = salida(PMSET, &["-g", "batt"])?;
        let nivel = texto.lines().find(|l| l.contains("InternalBattery"))?.split_whitespace().find_map(|p| p.strip_suffix("%;"))?.parse().ok()?;
        Some((nivel, texto.contains("'AC Power'")))
    }

    pub fn mantener_despierto(si: bool) {
        let mut actual = CAFEINA.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(mut hijo) = actual.take() {
            let _ = hijo.kill();
            let _ = hijo.wait();
        }
        if si {
            let pid = std::process::id().to_string();
            *actual = Command::new("/usr/bin/caffeinate").args(["-i", "-w", &pid]).stdin(Stdio::null()).spawn().ok();
        }
    }

    #[cfg(test)]
    mod pruebas {
        #[test]
        fn regla_acotada_a_pmset() {
            assert_eq!(super::regla("ana"), "ana ALL=(root) NOPASSWD: /usr/bin/pmset disablesleep 1, /usr/bin/pmset disablesleep 0");
        }
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
mod imp {
    pub fn activo() -> bool {
        false
    }

    pub fn disponible() -> bool {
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

pub use imp::{activar, activo, bateria, desactivar, disponible, mantener_despierto};
