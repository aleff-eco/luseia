use crate::{avisos, cuentas, rutas};
use chrono::DateTime;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::time::Duration;

const INTERVALO: f64 = 300.0;
const INTERVALO_FORZADO: f64 = 60.0;
const LOCAL_VIGENTE: f64 = 600.0;
const VIEJO: f64 = 900.0;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Datos {
    pub sesion: Option<f64>,
    pub semana: Option<f64>,
    pub reinicio: Option<f64>,
    pub reinicio_semana: Option<f64>,
    pub actualizado: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallo: Option<f64>,
    #[serde(skip_serializing_if = "is_zero")]
    pub fallos: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reintentar: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codigo: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fuente: Option<String>,
    pub viejo: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub servicio: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub nombre: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub iniciales: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub multiple: bool,
    pub barra: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub etiqueta: String,
}

pub type DatosCuentas = IndexMap<String, Datos>;

fn is_zero(n: &u32) -> bool {
    *n == 0
}

pub enum Fallo {
    Http(u16, Option<String>),
    Otro,
}

pub fn activa(id: &str) -> bool {
    cuentas::buscar(id).is_some_and(|cuenta| cuenta.activa)
}

fn token(cuenta: &cuentas::Cuenta) -> Option<Value> {
    let claves: &[&str] = match cuenta.servicio.as_str() {
        "Claude" => &["claudeAiOauth"],
        _ => &["tokens"],
    };
    let mut v = rutas::leer(&cuentas::credenciales(cuenta))?;
    for c in claves {
        v = v.get(c)?.clone();
    }
    Some(v)
}

pub fn sesion_iniciada(id: &str) -> bool {
    let Some(cuenta) = cuentas::buscar(id) else { return false };
    let clave = if cuenta.servicio == "Claude" { "accessToken" } else { "access_token" };
    token(&cuenta)
        .and_then(|t| t.get(clave).and_then(Value::as_str).map(|s| !s.is_empty()))
        .unwrap_or(false)
}

pub fn iso(t: &str) -> Option<f64> {
    DateTime::parse_from_rfc3339(t).ok().map(|d| d.timestamp_micros() as f64 / 1e6)
}

pub fn segundos(v: &Value) -> Option<f64> {
    match v {
        Value::String(s) => iso(s),
        Value::Number(n) => n.as_f64().map(|t| if t > 1e11 { t / 1000.0 } else { t }),
        _ => None,
    }
}

fn get(url: &str, cabeceras: &[(&str, String)]) -> Result<Value, Fallo> {
    let agente: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .http_status_as_error(false)
        .build()
        .into();
    let mut req = agente.get(url).header("User-Agent", "ai-uso/1");
    for (k, v) in cabeceras {
        req = req.header(*k, v.as_str());
    }
    let mut r = req.call().map_err(|_| Fallo::Otro)?;
    let codigo = r.status().as_u16();
    if codigo >= 400 {
        let espera = r.headers().get("retry-after").and_then(|v| v.to_str().ok()).map(String::from);
        return Err(Fallo::Http(codigo, espera));
    }
    let texto = r.body_mut().read_to_string().map_err(|_| Fallo::Otro)?;
    serde_json::from_str(&texto).map_err(|_| Fallo::Otro)
}

fn claude(cuenta: &cuentas::Cuenta) -> Result<Datos, Fallo> {
    let t = token(cuenta).ok_or(Fallo::Otro)?;
    let acceso = t.get("accessToken").and_then(Value::as_str).ok_or(Fallo::Otro)?;
    let d = get(
        "https://api.anthropic.com/api/oauth/usage",
        &[("Authorization", format!("Bearer {acceso}")), ("anthropic-beta", "oauth-2025-04-20".into())],
    )?;
    let (s, w) = (&d["five_hour"], &d["seven_day"]);
    Ok(Datos {
        sesion: s["utilization"].as_f64(),
        semana: w["utilization"].as_f64(),
        reinicio: s["resets_at"].as_str().and_then(iso),
        reinicio_semana: w["resets_at"].as_str().and_then(iso),
        ..Default::default()
    })
}

fn codex(cuenta: &cuentas::Cuenta) -> Result<Datos, Fallo> {
    let t = token(cuenta).ok_or(Fallo::Otro)?;
    let acceso = t.get("access_token").and_then(Value::as_str).ok_or(Fallo::Otro)?;
    let mut cabeceras = vec![("Authorization", format!("Bearer {acceso}"))];
    if let Some(cuenta) = t.get("account_id").and_then(Value::as_str) {
        cabeceras.push(("ChatGPT-Account-Id", cuenta.to_string()));
    }
    let d = get("https://chatgpt.com/backend-api/wham/usage", &cabeceras)?;
    let (s, w) = (&d["rate_limit"]["primary_window"], &d["rate_limit"]["secondary_window"]);
    let reinicio = |x: &Value| segundos(&x["reset_at"]).or_else(|| segundos(&x["resets_at"]));
    Ok(Datos {
        sesion: s["used_percent"].as_f64(),
        semana: w["used_percent"].as_f64(),
        reinicio: reinicio(s),
        reinicio_semana: reinicio(w),
        ..Default::default()
    })
}

pub fn espera(fallo: &Fallo, fallos: u32) -> f64 {
    if let Fallo::Http(_, Some(ra)) = fallo {
        let ra = ra.trim();
        if let Ok(n) = ra.parse::<u64>() {
            return (n as f64).clamp(60.0, 86400.0);
        }
        if let Ok(fecha) = DateTime::parse_from_rfc2822(ra) {
            return (fecha.timestamp() as f64 - rutas::ahora()).clamp(60.0, 86400.0);
        }
    }
    (120.0 * 2f64.powi(fallos as i32)).min(3600.0)
}

fn vencidas(mut d: Datos, ahora: f64) -> Datos {
    if d.reinicio.is_some_and(|r| r <= ahora) {
        d.sesion = Some(0.0);
        d.reinicio = None;
    }
    if d.reinicio_semana.is_some_and(|r| r <= ahora) {
        d.semana = Some(0.0);
        d.reinicio_semana = None;
    }
    d
}

pub fn consultar(red: bool, forzar: bool) -> DatosCuentas {
    let candado = if red { rutas::intentar_candado("uso.lock") } else { None };
    let red = red && candado.is_some();
    let prev: BTreeMap<String, Datos> = rutas::leer_como(&rutas::uso());
    let local: BTreeMap<String, Datos> = rutas::leer(&rutas::local())
        .and_then(|v| serde_json::from_value(v.clone()).ok().or_else(|| serde_json::from_value(v).ok().map(|d| BTreeMap::from([("Claude".into(), d)]))))
        .unwrap_or_default();
    let ahora = rutas::ahora();
    let mut datos = BTreeMap::new();
    let lista = cuentas::lista();
    for cuenta in lista.iter().filter(|cuenta| cuenta.activa) {
        let id = &cuenta.id;
        if !activa(id) {
            continue;
        }
        let local = local.get(id).filter(|_| cuenta.servicio == "Claude");
        if !sesion_iniciada(id) && local.is_none() {
            continue;
        }
        let anterior = prev.get(id).cloned().unwrap_or_default();
        if let Some(l) = local {
            let actualizado = l.actualizado.unwrap_or(0.0);
            if ahora - actualizado < LOCAL_VIGENTE && actualizado >= anterior.actualizado.unwrap_or(0.0) {
                datos.insert(id.clone(), Datos { fuente: Some("claude-code".into()), ..l.clone() });
                continue;
            }
        }
        let reautenticado = matches!(anterior.codigo, Some(401 | 403))
            && rutas::modificado(&cuentas::credenciales(cuenta)) > anterior.fallo.unwrap_or(0.0);
        let esperando = anterior.reintentar.unwrap_or(0.0) > ahora && !reautenticado;
        let ultimo = anterior.actualizado.unwrap_or(0.0).max(anterior.fallo.unwrap_or(0.0));
        let reciente = ahora - ultimo < if forzar { INTERVALO_FORZADO } else { INTERVALO };
        if !red || esperando || (reciente && !reautenticado) {
            datos.insert(id.clone(), anterior);
            continue;
        }
        let resultado = if cuenta.servicio == "Claude" { claude(cuenta) } else { codex(cuenta) };
        let nuevo = match resultado {
            Ok(d) => Datos { actualizado: Some(ahora), ..d },
            Err(fallo) => Datos {
                fallo: Some(ahora),
                fallos: anterior.fallos + 1,
                reintentar: Some(ahora + espera(&fallo, anterior.fallos)),
                codigo: match fallo {
                    Fallo::Http(c, _) => Some(c),
                    Fallo::Otro => None,
                },
                ..anterior
            },
        };
        datos.insert(id.clone(), nuevo);
    }
    if red {
        let _ = rutas::guardar(&rutas::uso(), &datos);
        avisos::evaluar_uso(&datos, ahora);
    }
    let detalles: BTreeMap<_, _> = cuentas::detalles().into_iter().collect();
    let multiples: BTreeMap<String, usize> = lista.iter().filter(|cuenta| cuenta.activa).fold(BTreeMap::new(), |mut total, cuenta| {
        *total.entry(cuenta.servicio.clone()).or_default() += 1;
        total
    });
    let mut resultado = DatosCuentas::new();
    for cuenta in lista {
        let id = cuenta.id;
        if let Some(d) = datos.remove(&id) {
            let viejo = ahora - d.actualizado.unwrap_or(0.0) > VIEJO;
            let detalle = detalles.get(&id);
            let servicio = detalle.map(|d| d.servicio.clone()).unwrap_or_default();
            let multiple = multiples.get(&servicio).copied().unwrap_or_default() > 1;
            let iniciales = detalle.map(|d| d.iniciales.clone()).unwrap_or_default();
            let etiqueta = if multiple { format!("{servicio} · {iniciales}") } else { servicio.clone() };
            resultado.insert(
                id,
                Datos {
                    viejo,
                    nombre: detalle.map(|d| d.nombre.clone()).unwrap_or_default(),
                    iniciales,
                    multiple,
                    barra: cuenta.barra,
                    etiqueta,
                    servicio,
                    ..vencidas(d, ahora)
                },
            );
        }
    }
    resultado
}

pub fn recibir(rl: &Value, visto: Option<f64>) {
    let dir = std::env::var_os("CLAUDE_CONFIG_DIR").map(std::path::PathBuf::from).unwrap_or_else(|| cuentas::dir_predeterminada("Claude"));
    let id = cuentas::id_para_dir("Claude", &dir).unwrap_or_else(|| "Claude".into());
    recibir_para(&id, rl, visto);
}

pub fn recibir_para(id: &str, rl: &Value, visto: Option<f64>) {
    if rl.get("five_hour").is_none() && rl.get("seven_day").is_none() {
        return;
    }
    let visto = visto.unwrap_or_else(rutas::ahora).min(rutas::ahora());
    let _candado = rutas::candado("claude-code.lock");
    let mut todos: BTreeMap<String, Datos> = rutas::leer(&rutas::local())
        .and_then(|v| serde_json::from_value(v.clone()).ok().or_else(|| serde_json::from_value(v).ok().map(|d| BTreeMap::from([("Claude".into(), d)]))))
        .unwrap_or_default();
    let d = todos.get(id).cloned().unwrap_or_default();
    let mut nuevo = d.clone();
    for (clave, ventana) in [("sesion", "five_hour"), ("semana", "seven_day")] {
        let Some(w) = rl.get(ventana) else { continue };
        let Some(uso) = w["used_percentage"].as_f64() else { continue };
        let reinicio = segundos(&w["resets_at"]);
        let previo = if clave == "sesion" { d.reinicio } else { d.reinicio_semana };
        if visto < d.actualizado.unwrap_or(0.0) && reinicio.unwrap_or(0.0) <= previo.unwrap_or(0.0) {
            continue;
        }
        if clave == "sesion" {
            nuevo.sesion = Some(uso);
            nuevo.reinicio = reinicio;
        } else {
            nuevo.semana = Some(uso);
            nuevo.reinicio_semana = reinicio;
        }
        nuevo.actualizado = Some(visto.max(d.actualizado.unwrap_or(0.0)));
    }
    if nuevo != d {
        todos.insert(id.to_string(), nuevo);
        let _ = rutas::guardar(&rutas::local(), &todos);
    }
}
