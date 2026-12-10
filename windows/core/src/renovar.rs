use crate::{avisos, closego, cuentas, errores, ping, rutas, statusline, tarea, uso};
use chrono::{Datelike, Duration, Local, NaiveDate, NaiveDateTime, TimeZone, Timelike};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const MARGEN: i64 = 60;
pub const VENTANA: i64 = 5 * 3600;
const HISTORIAL: usize = 20;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub activo: bool,
    pub cuentas: BTreeMap<String, bool>,
    pub elegidas: bool,
    pub desde: u32,
    pub hasta: u32,
    pub dias: Vec<u32>,
    pub rutas: BTreeMap<String, String>,
    pub despertar: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            activo: false,
            cuentas: BTreeMap::new(),
            elegidas: false,
            desde: 6,
            hasta: 24,
            dias: vec![0, 1, 2, 3, 4],
            rutas: BTreeMap::new(),
            despertar: false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cuenta {
    pub ultimo: Option<f64>,
    pub ventana_hasta: Option<f64>,
    pub fallos: u32,
    pub reintentar: Option<f64>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Estado {
    pub cuentas: BTreeMap<String, Cuenta>,
    pub historial: Vec<Value>,
    pub proximo: Option<f64>,
}

pub fn permitido(t: NaiveDateTime, cfg: &Config) -> bool {
    cfg.dias.contains(&t.weekday().num_days_from_monday()) && cfg.desde <= t.hour() && t.hour() < cfg.hasta
}

pub fn proximo_permitido(t: NaiveDateTime, cfg: &Config) -> Option<NaiveDateTime> {
    if permitido(t, cfg) {
        return Some(t);
    }
    let dia = t.date().and_hms_opt(0, 0, 0)?;
    (0..8)
        .map(|i| dia + Duration::days(i) + Duration::hours(cfg.desde as i64))
        .find(|inicio| *inicio >= t && permitido(*inicio, cfg))
}

pub fn siguiente(
    ahora: NaiveDateTime,
    cfg: &Config,
    reinicio: Option<NaiveDateTime>,
    semana_hasta: Option<NaiveDateTime>,
    reintentar: Option<NaiveDateTime>,
) -> Option<NaiveDateTime> {
    let margen = Duration::seconds(MARGEN);
    let mut desde = ahora;
    for x in [reinicio, semana_hasta].into_iter().flatten() {
        if x + margen > ahora {
            desde = desde.max(x + margen);
        }
    }
    if let Some(r) = reintentar.filter(|r| *r > ahora) {
        desde = desde.max(r);
    }
    proximo_permitido(desde, cfg)
}

pub fn vista(cfg: &Config, dia: NaiveDate) -> Vec<(NaiveDateTime, NaiveDateTime)> {
    let Some(inicio) = dia.and_hms_opt(0, 0, 0) else {
        return Vec::new();
    };
    let fin = inicio + Duration::hours(cfg.hasta as i64);
    let mut t = inicio + Duration::hours(cfg.desde as i64);
    let mut ventanas = Vec::new();
    while t < fin {
        ventanas.push((t, t + Duration::seconds(VENTANA)));
        t += Duration::seconds(VENTANA);
    }
    ventanas
}

pub fn validar(cambios: &Value, cfg: &Config) -> Config {
    let mut nuevo = cfg.clone();
    if let Some(activo) = cambios.get("activo").and_then(Value::as_bool) {
        nuevo.activo = activo;
    }
    if let Some(despertar) = cambios.get("despertar").and_then(Value::as_bool) {
        nuevo.despertar = despertar;
    }
    if let Some(cuentas) = cambios.get("cuentas").and_then(Value::as_object) {
        nuevo.elegidas = true;
        let validas: Vec<String> = crate::cuentas::lista().into_iter().map(|cuenta| cuenta.id).collect();
        for (nombre, valor) in cuentas {
            if let (true, Some(b)) = (validas.contains(nombre) || cfg.cuentas.contains_key(nombre), valor.as_bool()) {
                nuevo.cuentas.insert(nombre.clone(), b);
            }
        }
    }
    let hora = |clave: &str, actual: u32| match cambios.get(clave) {
        None => Some(actual as i64),
        Some(v) => v.as_i64(),
    };
    if let (Some(desde), Some(hasta)) = (hora("desde", cfg.desde), hora("hasta", cfg.hasta)) {
        if 0 <= desde && desde < hasta && hasta <= 24 {
            nuevo.desde = desde as u32;
            nuevo.hasta = hasta as u32;
        }
    }
    if let Some(dias) = cambios.get("dias").and_then(Value::as_array) {
        let dias: Option<Vec<u32>> = dias.iter().map(|d| d.as_u64().filter(|d| *d <= 6).map(|d| d as u32)).collect();
        if let Some(mut dias) = dias {
            dias.sort_unstable();
            dias.dedup();
            nuevo.dias = dias;
        }
    }
    nuevo
}

pub fn fecha(ts: f64) -> Option<NaiveDateTime> {
    Local.timestamp_opt(ts.floor() as i64, 0).single().map(|d| d.naive_local())
}

pub fn marca(t: NaiveDateTime) -> Option<f64> {
    Local.from_local_datetime(&t).earliest().map(|d| d.timestamp() as f64)
}

pub fn momento(cfg: &Config, d: &uso::Datos, e: &Cuenta, ahora: f64) -> Option<f64> {
    let reinicio = [d.reinicio, e.ventana_hasta].into_iter().flatten().reduce(f64::max);
    let semana = if d.semana.unwrap_or(0.0) >= 100.0 { d.reinicio_semana } else { None };
    let t = siguiente(
        fecha(ahora)?,
        cfg,
        reinicio.and_then(fecha),
        semana.and_then(fecha),
        e.reintentar.and_then(fecha),
    )?;
    marca(t)
}

pub fn anotar(estado: &mut Estado, nombre: &str, res: &ping::Resultado, ahora: f64) {
    let e = estado.cuentas.entry(nombre.to_string()).or_default();
    if res.ok {
        e.ultimo = Some(ahora);
        e.ventana_hasta = Some(res.reinicio.unwrap_or(ahora + VENTANA as f64));
        e.fallos = 0;
        e.reintentar = None;
    } else {
        e.fallos += 1;
        e.reintentar = Some(ahora + (60.0 * 2f64.powi(e.fallos as i32 - 1)).min(1800.0));
    }
    let mut entrada = json!({"ts": ahora.round(), "cuenta": nombre, "ok": res.ok});
    if let Some(r) = res.reinicio {
        entrada["reinicio"] = json!(r);
    }
    if let Some(t) = res.tokens {
        entrada["tokens"] = json!(t);
    }
    if let Some(err) = &res.error {
        entrada["error"] = json!(err);
    }
    estado.historial.push(entrada);
    let sobra = estado.historial.len().saturating_sub(HISTORIAL);
    estado.historial.drain(..sobra);
}

fn cuentas_efectivas(mut cfg: Config, disponibles: impl IntoIterator<Item = (String, bool)>) -> Config {
    if cfg.elegidas {
        return cfg;
    }
    cfg.cuentas = disponibles.into_iter().collect();
    cfg
}

pub fn config() -> Config {
    let disponibles = cuentas::lista()
        .into_iter()
        .map(|cuenta| {
            let activa = cuenta.activa && cuentas::sesion_iniciada(&cuenta);
            (cuenta.id, activa)
        })
        .collect::<Vec<_>>();
    cuentas_efectivas(rutas::leer_como(&rutas::renovar()), disponibles)
}

pub fn tick() -> Option<f64> {
    let _candado = rutas::candado("renovar.lock");
    let cfg = config();
    let mut estado: Estado = rutas::leer_como(&rutas::estado());
    let datos = uso::consultar(false, false);
    let mut proximos = Vec::new();
    for cuenta in cuentas::lista() {
        let nombre = cuenta.id.as_str();
        if !(cfg.activo && cfg.cuentas.get(nombre).copied().unwrap_or(false) && cuenta.activa && cuentas::sesion_iniciada(&cuenta)) {
            continue;
        }
        let d = datos.get(nombre).cloned().unwrap_or_default();
        let e = estado.cuentas.get(nombre).cloned().unwrap_or_default();
        let mut t = momento(&cfg, &d, &e, rutas::ahora());
        if t.is_some_and(|x| x <= rutas::ahora()) {
            let res = ping::ping(nombre, &cfg);
            let fallos_antes = e.fallos;
            anotar(&mut estado, nombre, &res, rutas::ahora());
            if !res.ok {
                errores::registrar("Fresh Start", &format!("{nombre}: {}", res.error.as_deref().unwrap_or("error")));
            }
            avisos::resultado_fresh(nombre, &res, &cfg, rutas::ahora(), fallos_antes);
            let e = estado.cuentas.get(nombre).cloned().unwrap_or_default();
            t = momento(&cfg, &d, &e, rutas::ahora());
        }
        proximos.extend(t);
    }
    estado.proximo = proximos.into_iter().reduce(f64::min);
    let _ = rutas::guardar(&rutas::estado(), &estado);
    tarea::armar(estado.proximo.filter(|_| cfg.despertar));
    estado.proximo
}

pub fn estado_json() -> Value {
    let cfg = config();
    let estado: Estado = rutas::leer_como(&rutas::estado());
    let hoy = Local::now().date_naive();
    let dia = (0..8)
        .map(|i| hoy + Duration::days(i))
        .find(|d| cfg.dias.contains(&d.weekday().num_days_from_monday()))
        .unwrap_or(hoy);
    let vista: Vec<Value> = vista(&cfg, dia)
        .into_iter()
        .filter_map(|(a, b)| Some(json!([marca(a)?, marca(b)?])))
        .collect();
    let desde = estado.historial.len().saturating_sub(10);
    json!({
        "activo": cfg.activo,
        "cuentas": cfg.cuentas,
        "desde": cfg.desde,
        "hasta": cfg.hasta,
        "dias": cfg.dias,
        "despertar": cfg.despertar,
        "disponibles": cuentas::lista().into_iter().filter(|cuenta| cuenta.activa && cuentas::sesion_iniciada(cuenta)).map(|cuenta| cuenta.id).collect::<Vec<_>>(),
        "proximo": if cfg.activo { estado.proximo } else { None },
        "vista": vista,
        "historial": &estado.historial[desde..],
    })
}

pub fn restablecer() -> Value {
    let rutas_cli = config().rutas;
    closego::desactivar();
    tarea::armar(None);
    for ruta in [rutas::estado(), rutas::uso(), rutas::local(), rutas::cache().join("tarea.json")] {
        let _ = std::fs::remove_file(ruta);
    }
    let _ = std::fs::remove_dir_all(rutas::ping());
    let _ = std::fs::remove_file(rutas::cuentas());
    let _ = std::fs::remove_file(rutas::servicios());
    let _ = std::fs::remove_file(rutas::avisos());
    let _ = std::fs::remove_file(rutas::avisos_estado());
    let _ = rutas::guardar(&rutas::renovar(), &Config { rutas: rutas_cli, ..Config::default() });
    if let Ok(exe) = std::env::current_exe() {
        let _ = statusline::instalar(&exe);
    }
    estado_json()
}

pub fn cambiar(cambios: &Value) -> Value {
    let previo = config();
    let mut cfg = validar(cambios, &previo);
    cfg.rutas = ["Claude", "Codex"]
        .iter()
        .filter_map(|n| Some((n.to_string(), ping::binario(n, &previo)?.to_string_lossy().into_owned())))
        .collect();
    let _ = rutas::guardar(&rutas::renovar(), &cfg);
    if previo.activo != cfg.activo {
        avisos::estado_fresh(&cfg, cfg.activo);
    }
    if !cfg.activo || !cfg.despertar {
        tarea::armar(None);
    }
    estado_json()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resolver(cfg: Config, sesiones: &[&str]) -> Config {
        cuentas_efectivas(cfg, ["Claude", "Codex"].into_iter().map(|nombre| (nombre.to_string(), sesiones.contains(&nombre))))
    }

    #[test]
    fn elige_solo_codex_con_sesion() {
        let cfg = resolver(Config::default(), &["Codex"]);
        assert_eq!(cfg.cuentas, BTreeMap::from([("Claude".to_string(), false), ("Codex".to_string(), true)]));
    }

    #[test]
    fn elige_ambas_con_sesion() {
        let cfg = resolver(Config::default(), &["Claude", "Codex"]);
        assert!(cfg.cuentas.values().all(|elegida| *elegida));
    }

    #[test]
    fn usa_claude_si_no_hay_sesiones() {
        let cfg = resolver(Config::default(), &[]);
        assert!(cfg.cuentas.values().all(|activa| !activa));
    }

    #[test]
    fn respeta_cuentas_elegidas() {
        let cfg = Config {
            cuentas: BTreeMap::from([("Claude".to_string(), false), ("Codex".to_string(), true)]),
            elegidas: true,
            ..Config::default()
        };
        assert_eq!(resolver(cfg.clone(), &[]).cuentas, cfg.cuentas);
    }
}
