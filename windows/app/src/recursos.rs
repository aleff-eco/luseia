use serde_json::{json, Value};

#[derive(Default)]
pub struct Muestreo {
    sistema: Option<(u64, u64)>,
    propio: Option<(u64, std::time::Instant)>,
    gpu: Option<(isize, isize)>,
    #[cfg(not(windows))]
    equipo: Option<sysinfo::System>,
}

#[cfg(windows)]
mod imp {
    use super::Muestreo;
    use serde_json::{json, Value};
    use std::collections::{HashMap, HashSet};
    use std::time::Instant;
    use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::Performance::{
        PdhAddEnglishCounterW, PdhCollectQueryData, PdhGetFormattedCounterArrayW, PdhOpenQueryW, PDH_FMT_COUNTERVALUE_ITEM_W,
        PDH_FMT_DOUBLE, PDH_MORE_DATA,
    };
    use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcessId, GetProcessTimes, GetSystemTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    fn n(f: FILETIME) -> u64 {
        ((f.dwHighDateTime as u64) << 32) | f.dwLowDateTime as u64
    }

    fn arbol() -> Vec<u32> {
        let mut padres: HashMap<u32, Vec<u32>> = HashMap::new();
        unsafe {
            let foto = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if foto != INVALID_HANDLE_VALUE {
                let mut e: PROCESSENTRY32W = std::mem::zeroed();
                e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
                let mut hay = Process32FirstW(foto, &mut e) != 0;
                while hay {
                    padres.entry(e.th32ParentProcessID).or_default().push(e.th32ProcessID);
                    hay = Process32NextW(foto, &mut e) != 0;
                }
                CloseHandle(foto);
            }
        }
        let raiz = unsafe { GetCurrentProcessId() };
        let (mut todos, mut pendientes, mut vistos) = (vec![], vec![raiz], HashSet::new());
        while let Some(pid) = pendientes.pop() {
            if vistos.insert(pid) {
                todos.push(pid);
                pendientes.extend(padres.get(&pid).into_iter().flatten().copied());
            }
        }
        todos
    }

    fn proceso(pid: u32) -> Option<(u64, u64)> {
        unsafe {
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if h.is_null() {
                return None;
            }
            let (mut a, mut b, mut k, mut u): (FILETIME, FILETIME, FILETIME, FILETIME) = std::mem::zeroed();
            let mut m: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
            m.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
            let cpu = (GetProcessTimes(h, &mut a, &mut b, &mut k, &mut u) != 0).then(|| n(k) + n(u)).unwrap_or(0);
            let ram = (K32GetProcessMemoryInfo(h, &mut m, m.cb) != 0).then(|| m.WorkingSetSize as u64).unwrap_or(0);
            CloseHandle(h);
            Some((cpu, ram))
        }
    }

    fn ancho(texto: &str) -> Vec<u16> {
        texto.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn texto(p: *const u16) -> String {
        if p.is_null() {
            return String::new();
        }
        let largo = (0..).take_while(|&i| unsafe { *p.add(i) } != 0).count();
        String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(p, largo) })
    }

    fn motores_gpu(m: &mut Muestreo) -> Option<Vec<(String, f64)>> {
        unsafe {
            if m.gpu.is_none() {
                let mut consulta = std::mem::zeroed();
                if PdhOpenQueryW(std::ptr::null(), 0, &mut consulta) != 0 {
                    return None;
                }
                let mut contador = std::mem::zeroed();
                let ruta = ancho("\\GPU Engine(*)\\Utilization Percentage");
                if PdhAddEnglishCounterW(consulta, ruta.as_ptr(), 0, &mut contador) != 0 {
                    return None;
                }
                PdhCollectQueryData(consulta);
                m.gpu = Some((consulta as isize, contador as isize));
                return None;
            }
            let (consulta, contador) = m.gpu?;
            PdhCollectQueryData(consulta as _);
            let (mut tam, mut cuenta) = (0u32, 0u32);
            if PdhGetFormattedCounterArrayW(contador as _, PDH_FMT_DOUBLE, &mut tam, &mut cuenta, std::ptr::null_mut()) != PDH_MORE_DATA as u32 {
                return None;
            }
            let item = std::mem::size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>();
            let mut bufer: Vec<PDH_FMT_COUNTERVALUE_ITEM_W> = Vec::with_capacity(tam as usize / item + 1);
            if PdhGetFormattedCounterArrayW(contador as _, PDH_FMT_DOUBLE, &mut tam, &mut cuenta, bufer.as_mut_ptr()) != 0 {
                return None;
            }
            bufer.set_len(cuenta as usize);
            Some(bufer.iter().map(|i| (texto(i.szName), i.FmtValue.Anonymous.doubleValue)).collect())
        }
    }

    fn uso_gpu<'a>(motores: impl Iterator<Item = &'a (String, f64)>) -> f64 {
        let mut por_tipo: HashMap<&str, f64> = HashMap::new();
        for (nombre, valor) in motores {
            let tipo = nombre.rsplit("engtype_").next().unwrap_or("");
            *por_tipo.entry(tipo).or_default() += valor;
        }
        por_tipo.into_values().fold(0.0, f64::max).min(100.0)
    }

    pub fn medir(m: &mut Muestreo) -> Value {
        let (mut idle, mut kernel, mut user): (FILETIME, FILETIME, FILETIME) = unsafe { std::mem::zeroed() };
        let mut cpu = None;
        if unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } != 0 {
            let (libre, total) = (n(idle), n(kernel) + n(user));
            if let Some((l0, t0)) = m.sistema.filter(|(_, t0)| total > *t0) {
                cpu = Some(100.0 * (1.0 - (libre.saturating_sub(l0)) as f64 / (total - t0) as f64));
            }
            m.sistema = Some((libre, total));
        }
        let mut memoria: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        memoria.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        let (usada, total) = if unsafe { GlobalMemoryStatusEx(&mut memoria) } != 0 {
            (Some(memoria.ullTotalPhys - memoria.ullAvailPhys), Some(memoria.ullTotalPhys))
        } else {
            (None, None)
        };
        let pids = arbol();
        let (cpu_propio, ram_propia) = pids.iter().copied().filter_map(proceso).fold((0, 0), |(c, r), (pc, pr)| (c + pc, r + pr));
        let motores = motores_gpu(m);
        let gpu_sistema = motores.as_ref().map(|v| uso_gpu(v.iter()));
        let prefijos: Vec<String> = pids.iter().map(|p| format!("pid_{p}_")).collect();
        let gpu_propia = motores
            .as_ref()
            .map(|v| uso_gpu(v.iter().filter(|(n, _)| prefijos.iter().any(|p| n.starts_with(p.as_str())))));
        let ahora = Instant::now();
        let nucleos = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) as f64;
        let propio = m.propio.and_then(|(c0, t0)| {
            let intervalo = ahora.duration_since(t0).as_secs_f64() * 1e7 * nucleos;
            (intervalo > 0.0).then(|| 100.0 * cpu_propio.saturating_sub(c0) as f64 / intervalo)
        });
        m.propio = Some((cpu_propio, ahora));
        json!({
            "sistema": {"cpu": cpu, "usada": usada, "total": total, "gpu": gpu_sistema},
            "propio": {"cpu": propio, "ram": ram_propia, "gpu": gpu_propia},
        })
    }
}

#[cfg(windows)]
pub fn medir(m: &mut Muestreo) -> Value {
    imp::medir(m)
}

#[cfg(not(windows))]
pub fn medir(m: &mut Muestreo) -> Value {
    use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};
    let _ = (&m.sistema, &m.propio, &m.gpu);
    if m.equipo.is_none() {
        m.equipo = System::new().ok();
    }
    let Some(equipo) = m.equipo.as_mut() else { return json!({"sistema": {}, "propio": {}}) };
    equipo.refresh_cpu_usage();
    equipo.refresh_memory();
    let nucleos = equipo.cpus().len().max(1) as f32;
    let propio = sysinfo::get_current_pid().ok().and_then(|pid| {
        equipo.refresh_processes_specifics(ProcessesToUpdate::Some(&[pid]), true, ProcessRefreshKind::nothing().with_cpu().with_memory());
        equipo.process(pid).map(|p| (p.cpu_usage() / nucleos, p.memory()))
    });
    json!({
        "sistema": {"cpu": equipo.global_cpu_usage(), "usada": equipo.used_memory(), "total": equipo.total_memory()},
        "propio": {"cpu": propio.map(|p| p.0), "ram": propio.map(|p| p.1)},
    })
}
