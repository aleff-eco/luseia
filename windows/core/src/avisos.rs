use crate::{cuentas, renovar, rutas, uso};
use chrono::{Datelike, Timelike};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::time::Duration;

const ICONO: &str = "https://raw.githubusercontent.com/aleff-eco/luseia/main/docs/logo.png";
const UMBRALES_VALIDOS: [u32; 5] = [75, 80, 90, 95, 100];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Eventos {
    pub estado: bool,
    pub fresh: bool,
    pub fallo: bool,
    pub uso: bool,
    pub listo: bool,
    pub sesion: bool,
}

impl Default for Eventos {
    fn default() -> Self {
        Self { estado: true, fresh: true, fallo: true, uso: true, listo: true, sesion: true }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub activo: bool,
    pub servidor: String,
    pub tema: String,
    pub token: String,
    pub umbrales: Vec<u32>,
    pub eventos: Eventos,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            activo: false,
            servidor: "https://ntfy.sh".into(),
            tema: String::new(),
            token: String::new(),
            umbrales: vec![80, 95, 100],
            eventos: Eventos::default(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Nivel {
    ventana: i64,
    nivel: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Estado {
    uso: BTreeMap<String, Nivel>,
    semana: BTreeMap<String, Nivel>,
    listo: BTreeMap<String, i64>,
    sesion: BTreeMap<String, bool>,
    dia: String,
    iniciado: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct Aviso {
    titulo: String,
    mensaje: String,
    prioridad: u8,
}

impl Aviso {
    fn segun(
        espanol: bool,
        es: (impl Into<String>, impl Into<String>),
        en: (impl Into<String>, impl Into<String>),
        prioridad: u8,
    ) -> Self {
        let (titulo, mensaje) = if espanol { (es.0.into(), es.1.into()) } else { (en.0.into(), en.1.into()) };
        Self { titulo, mensaje, prioridad }
    }
}

pub struct Cambio {
    pub estado: Value,
    pub probar: bool,
}

fn servidor_valido(servidor: &str) -> bool {
    (servidor.starts_with("https://") || servidor.starts_with("http://")) && servidor.len() > servidor.find("://").unwrap_or(servidor.len()) + 3
}

fn normalizar(mut cfg: Config) -> Config {
    cfg.servidor = cfg.servidor.trim_end_matches('/').to_string();
    cfg.umbrales.retain(|u| UMBRALES_VALIDOS.contains(u));
    cfg.umbrales.sort_unstable();
    cfg.umbrales.dedup();
    cfg
}

fn campo_evento<'a>(eventos: &'a mut Eventos, clave: &str) -> Option<&'a mut bool> {
    match clave {
        "estado" => Some(&mut eventos.estado),
        "fresh" => Some(&mut eventos.fresh),
        "fallo" => Some(&mut eventos.fallo),
        "uso" => Some(&mut eventos.uso),
        "listo" => Some(&mut eventos.listo),
        "sesion" => Some(&mut eventos.sesion),
        _ => None,
    }
}

fn validar(cambios: &Value, actual: &Config) -> Result<Config, String> {
    let objeto = cambios.as_object().ok_or_else(|| "configuración inválida".to_string())?;
    let mut cfg = actual.clone();
    if let Some(valor) = objeto.get("activo") {
        cfg.activo = valor.as_bool().ok_or_else(|| "activo inválido".to_string())?;
    }
    if let Some(valor) = objeto.get("servidor") {
        cfg.servidor = valor.as_str().ok_or_else(|| "servidor inválido".to_string())?.trim_end_matches('/').to_string();
        if !servidor_valido(&cfg.servidor) {
            return Err("servidor inválido".into());
        }
    }
    for clave in ["tema", "token"] {
        if let Some(valor) = objeto.get(clave) {
            let texto = valor.as_str().ok_or_else(|| format!("{clave} inválido"))?.to_string();
            if clave == "tema" {
                cfg.tema = texto;
            } else {
                cfg.token = texto;
            }
        }
    }
    if let Some(valor) = objeto.get("umbrales") {
        let valores = valor.as_array().ok_or_else(|| "umbrales inválidos".to_string())?;
        cfg.umbrales = valores
            .iter()
            .map(|v| v.as_u64().and_then(|u| u32::try_from(u).ok()).ok_or_else(|| "umbrales inválidos".to_string()))
            .collect::<Result<Vec<_>, _>>()?;
    }
    if let Some(valor) = objeto.get("eventos") {
        let eventos = valor.as_object().ok_or_else(|| "eventos inválidos".to_string())?;
        for (clave, valor) in eventos {
            let activo = valor.as_bool().ok_or_else(|| format!("evento {clave} inválido"))?;
            if let Some(evento) = campo_evento(&mut cfg.eventos, clave) {
                *evento = activo;
            }
        }
    }
    cfg = normalizar(cfg);
    if !servidor_valido(&cfg.servidor) {
        return Err("servidor inválido".into());
    }
    Ok(cfg)
}

fn tema_aleatorio() -> Result<String, String> {
    let mut bytes = [0u8; 10];
    getrandom::fill(&mut bytes).map_err(|e| e.to_string())?;
    Ok(format!("luse-{}", bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()))
}

pub fn config() -> Config {
    normalizar(rutas::leer(&rutas::avisos()).and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default())
}

fn estado_json_de(cfg: &Config) -> Value {
    json!({
        "activo": cfg.activo,
        "servidor": cfg.servidor,
        "tema": cfg.tema,
        "token": !cfg.token.is_empty(),
        "umbrales": cfg.umbrales,
        "eventos": cfg.eventos,
        "enlace": if cfg.tema.is_empty() { String::new() } else { format!("{}/{}", cfg.servidor, cfg.tema) },
        "qr": if cfg.tema.is_empty() { Vec::new() } else { qr_filas(&format!("{}/{}", cfg.servidor, cfg.tema)) },
    })
}

fn qr_filas(texto: &str) -> Vec<String> {
    let Ok(codigo) = qrcode::QrCode::new(texto) else { return Vec::new() };
    let colores = codigo.to_colors();
    colores
        .chunks(codigo.width())
        .map(|fila| fila.iter().map(|c| if *c == qrcode::Color::Dark { '1' } else { '0' }).collect())
        .collect()
}

pub fn estado_json() -> Value {
    estado_json_de(&config())
}

pub fn configurar(cambios: &Value) -> Result<Cambio, String> {
    let previo = config();
    let mut cfg = validar(cambios, &previo)?;
    let probar = cambios.get("activo").and_then(Value::as_bool) == Some(true);
    if cfg.activo && cfg.tema.is_empty() {
        cfg.tema = tema_aleatorio()?;
    }
    rutas::guardar(&rutas::avisos(), &cfg).map_err(|e| e.to_string())?;
    if !previo.activo && cfg.activo {
        let _ = std::fs::remove_file(rutas::avisos_estado());
    }
    Ok(Cambio { estado: estado_json_de(&cfg), probar })
}

pub fn es_espanol() -> bool {
    for clave in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if std::env::var(clave).is_ok_and(|v| v.to_ascii_lowercase().starts_with("es")) {
            return true;
        }
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::Globalization::GetUserDefaultLocaleName;
        let mut nombre = [0u16; 85];
        let largo = unsafe { GetUserDefaultLocaleName(nombre.as_mut_ptr(), nombre.len() as i32) };
        if largo > 1 {
            return String::from_utf16_lossy(&nombre[..largo as usize - 1]).to_ascii_lowercase().starts_with("es");
        }
    }
    #[cfg(target_os = "macos")]
    {
        static IDIOMA: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        return *IDIOMA.get_or_init(|| {
            std::process::Command::new("/usr/bin/defaults")
                .args(["read", "-g", "AppleLanguages"])
                .output()
                .ok()
                .and_then(|salida| String::from_utf8(salida.stdout).ok())
                .is_some_and(|texto| primer_idioma(&texto).starts_with("es"))
        });
    }
    #[allow(unreachable_code)]
    false
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn primer_idioma(lista: &str) -> String {
    lista.lines().nth(1).unwrap_or_default().trim().trim_end_matches(',').trim_matches('"').to_ascii_lowercase()
}

fn equipo() -> String {
    ["COMPUTERNAME", "HOSTNAME"]
        .into_iter()
        .find_map(|clave| std::env::var(clave).ok().filter(|v| !v.is_empty()))
        .or_else(|| sysinfo::System::host_name().ok())
        .and_then(|nombre| nombre.split('.').next().map(str::to_string))
        .unwrap_or_else(|| "LUSE".into())
}

fn enviar(cfg: &Config, aviso: Aviso) -> bool {
    if cfg.tema.is_empty() {
        return false;
    }
    let agente: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(5)))
        .http_status_as_error(false)
        .build()
        .into();
    let mut peticion = agente.post(&cfg.servidor).header("Content-Type", "application/json");
    if !cfg.token.is_empty() {
        peticion = peticion.header("Authorization", &format!("Bearer {}", cfg.token));
    }
    let cuerpo = serde_json::to_vec(&json!({
        "topic": cfg.tema,
        "title": aviso.titulo,
        "message": aviso.mensaje,
        "priority": aviso.prioridad,
        "tags": [equipo()],
        "icon": ICONO,
    }))
    .unwrap_or_default();
    peticion.send(cuerpo).is_ok()
}

fn despachar(evento: &str, aviso: Aviso, asincrono: bool) {
    let mut cfg = config();
    if !(cfg.activo && campo_evento(&mut cfg.eventos, evento).is_some_and(|activo| *activo)) {
        return;
    }
    if asincrono {
        std::thread::spawn(move || {
            let _ = enviar(&cfg, aviso);
        });
    } else {
        let _ = enviar(&cfg, aviso);
    }
}

fn prueba() -> Aviso {
    Aviso::segun(
        es_espanol(),
        ("Los avisos de LUSE están activos", "Aquí te avisaremos sobre tu uso y Fresh Start."),
        ("LUSE alerts are active", "We'll notify you here about your usage and Fresh Start."),
        3,
    )
}

pub fn probar() -> bool {
    enviar(&config(), prueba())
}

pub fn probar_async() {
    let cfg = config();
    let aviso = prueba();
    std::thread::spawn(move || {
        let _ = enviar(&cfg, aviso);
    });
}

fn horas(cfg: &renovar::Config) -> String {
    (cfg.desde..cfg.hasta).step_by((renovar::VENTANA / 3600) as usize).map(|hora| format!("{hora:02}:00")).collect::<Vec<_>>().join(" · ")
}

fn dias(cfg: &renovar::Config, espanol: bool) -> String {
    let nombres = if espanol {
        ["lunes", "martes", "miércoles", "jueves", "viernes", "sábado", "domingo"]
    } else {
        ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"]
    };
    let elegidos = cfg.dias.iter().filter_map(|d| nombres.get(*d as usize)).copied().collect::<Vec<_>>();
    let seguidos = cfg.dias.len() > 1 && cfg.dias.windows(2).all(|dias| dias[1] == dias[0] + 1);
    if seguidos {
        if espanol { format!("de {} a {}", elegidos[0], elegidos[elegidos.len() - 1]) } else { format!("{} through {}", elegidos[0], elegidos[elegidos.len() - 1]) }
    } else if let Some((ultimo, anteriores)) = elegidos.split_last() {
        if anteriores.is_empty() {
            (*ultimo).into()
        } else {
            format!("{} {} {ultimo}", anteriores.join(", "), if espanol { "y" } else { "and" })
        }
    } else {
        String::new()
    }
}

pub fn estado_fresh(cfg: &renovar::Config, activo: bool) {
    let es = es_espanol();
    let aviso = if activo {
        let inicio = format!("{:02}:00", cfg.desde);
        let dias_es = dias(cfg, true);
        Aviso::segun(
            es,
            ("Fresh Start activado", if dias_es.is_empty() { format!("Desde las {inicio}.") } else { format!("{}{} desde las {inicio}.", dias_es[..1].to_uppercase(), &dias_es[1..]) }),
            ("Fresh Start on", if cfg.dias.is_empty() { format!("From {inicio}.") } else { format!("{} from {inicio}.", dias(cfg, false)) }),
            3,
        )
    } else {
        Aviso::segun(es, ("Fresh Start desactivado", "Las ventanas ya no se iniciarán automáticamente."), ("Fresh Start off", "Windows will no longer start automatically."), 2)
    };
    despachar("estado", aviso, true);
}

pub fn estado_close_go(activo: bool) {
    let es = es_espanol();
    let aviso = if activo {
        Aviso::segun(es, ("Close & Go activado", "Puedes cerrar la tapa. Los agentes seguirán trabajando."), ("Close & Go on", "You can close the lid. Agents will keep working."), 3)
    } else {
        Aviso::segun(es, ("Close & Go desactivado", "El equipo vuelve a suspenderse al cerrar la tapa."), ("Close & Go off", "Closing the lid suspends the computer again."), 2)
    };
    despachar("estado", aviso, true);
}

fn reloj(ts: f64) -> String {
    renovar::fecha(ts.round()).map(|t| format!("{:02}:{:02}", t.hour(), t.minute())).unwrap_or_else(|| "--:--".into())
}

fn inicio_actual(cfg: &renovar::Config, ahora: f64) -> f64 {
    let Some(t) = renovar::fecha(ahora) else { return ahora };
    let transcurridas = t.hour().saturating_sub(cfg.desde) as i64 / (renovar::VENTANA / 3600);
    ahora - (t.hour() as i64 * 3600 + t.minute() as i64 * 60 + t.second() as i64) as f64
        + (cfg.desde as i64 * 3600 + transcurridas * renovar::VENTANA) as f64
}

pub fn resultado_fresh(nombre: &str, res: &crate::ping::Resultado, cfg: &renovar::Config, ahora: f64, fallos_antes: u32) {
    let es = es_espanol();
    let titulo = cuentas::titulo(nombre);
    if res.ok {
        let _candado = rutas::candado("avisos.lock");
        let mut estado: Estado = rutas::leer_como(&rutas::avisos_estado());
        let dia = renovar::fecha(ahora).map(|t| t.format("%Y-%m-%d").to_string()).unwrap_or_default();
        let primero = estado.dia != dia;
        estado.dia = dia;
        let _ = rutas::guardar(&rutas::avisos_estado(), &estado);
        let siguiente = res.reinicio.unwrap_or_else(|| inicio_actual(cfg, ahora) + renovar::VENTANA as f64);
        let mut mensaje = if es { format!("Disponible hasta las {}.", reloj(siguiente)) } else { format!("Available until {}.", reloj(siguiente)) };
        if primero {
            mensaje.push_str(if es { "\nHoy: " } else { "\nToday: " });
            mensaje.push_str(&horas(cfg));
        }
        despachar(
            "fresh",
            Aviso {
                titulo: if es { format!("{titulo}: ventana iniciada") } else { format!("{titulo}: window started") },
                mensaje,
                prioridad: 3,
            },
            false,
        );
    } else if fallos_antes == 0 {
        despachar(
            "fallo",
            Aviso::segun(
                es,
                (format!("No se pudo iniciar la ventana de {titulo}"), "LUSE lo volverá a intentar en unos minutos."),
                (format!("Couldn't start the {titulo} window"), "LUSE will try again in a few minutes."),
                4,
            ),
            false,
        );
    }
}

fn clave_ventana(ts: f64) -> i64 {
    (ts / 60.0).round() as i64
}

fn nivel(uso: Option<f64>, umbrales: &[u32]) -> u32 {
    let uso = uso.unwrap_or(0.0);
    umbrales.iter().copied().filter(|u| *u as f64 <= uso).max().unwrap_or(0)
}

fn cruzar(niveles: &mut BTreeMap<String, Nivel>, nombre: &str, ventana: Option<f64>, actual: u32, iniciado: bool) -> bool {
    let Some(ventana) = ventana.map(clave_ventana) else { return false };
    let Some(anterior) = niveles.get(nombre).cloned() else {
        niveles.insert(nombre.into(), Nivel { ventana, nivel: actual });
        return false;
    };
    let cruzo = iniciado && actual > 0 && (anterior.ventana != ventana || actual > anterior.nivel);
    let guardado = if anterior.ventana == ventana { anterior.nivel.max(actual) } else { actual };
    niveles.insert(nombre.into(), Nivel { ventana, nivel: guardado });
    cruzo
}

fn fecha_reinicio(ts: f64, espanol: bool) -> String {
    let Some(t) = renovar::fecha(ts.round()) else { return reloj(ts) };
    let dias_es = ["lunes", "martes", "miércoles", "jueves", "viernes", "sábado", "domingo"];
    let dias_en = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
    let dia = if espanol { dias_es[t.weekday().num_days_from_monday() as usize] } else { dias_en[t.weekday().num_days_from_monday() as usize] };
    if espanol { format!("{dia} a las {:02}:{:02}", t.hour(), t.minute()) } else { format!("{dia} at {:02}:{:02}", t.hour(), t.minute()) }
}

fn fresh_iniciara(nombre: &str, reinicio: f64, cfg: &renovar::Config) -> bool {
    cfg.activo
        && cfg.cuentas.get(nombre).copied().unwrap_or(false)
        && renovar::fecha(reinicio + renovar::MARGEN as f64).is_some_and(|t| renovar::permitido(t, cfg))
}

fn decidir_uso(
    cfg: &Config,
    estado: &mut Estado,
    datos: &BTreeMap<String, uso::Datos>,
    fresh: &renovar::Config,
    ahora: f64,
    espanol: bool,
) -> Vec<(&'static str, Aviso)> {
    let iniciado = estado.iniciado;
    let mut avisos = Vec::new();
    for (nombre, d) in datos {
        let titulo = cuentas::titulo(nombre);
        let actual = nivel(d.sesion, &cfg.umbrales);
        if cruzar(&mut estado.uso, nombre, d.reinicio, actual, iniciado) && cfg.eventos.uso {
            let limite = actual == 100;
            avisos.push((
                "uso",
                Aviso::segun(
                    espanol,
                    (
                        if limite { format!("{titulo} alcanzó el límite") } else { format!("{titulo} usó el {actual} % de la sesión") },
                        if limite {
                            format!("Podrás usarlo de nuevo a las {}.", reloj(d.reinicio.unwrap_or(0.0)))
                        } else {
                            format!("Se restablece a las {}.", reloj(d.reinicio.unwrap_or(0.0)))
                        },
                    ),
                    (
                        if limite { format!("{titulo} reached the limit") } else { format!("{titulo} used {actual}% of the session") },
                        if limite {
                            format!("You can use it again at {}.", reloj(d.reinicio.unwrap_or(0.0)))
                        } else {
                            format!("Resets at {}.", reloj(d.reinicio.unwrap_or(0.0)))
                        },
                    ),
                    if limite { 5 } else { 3 },
                ),
            ));
        }

        let semanal = nivel(d.semana, &[90, 100]);
        if cruzar(&mut estado.semana, nombre, d.reinicio_semana, semanal, iniciado) && cfg.eventos.uso {
            avisos.push((
                "uso",
                Aviso::segun(
                    espanol,
                    (format!("{titulo} usó el {semanal} % de la semana"), format!("Se restablece el {}.", fecha_reinicio(d.reinicio_semana.unwrap_or(0.0), true))),
                    (format!("{titulo} used {semanal}% of the week"), format!("Resets {}.", fecha_reinicio(d.reinicio_semana.unwrap_or(0.0), false))),
                    3,
                ),
            ));
        }

        let vencida = matches!(d.codigo, Some(401 | 403)) && d.actualizado.unwrap_or(0.0) <= d.fallo.unwrap_or(0.0);
        match estado.sesion.insert(nombre.clone(), vencida) {
            Some(false) if vencida && cfg.eventos.sesion => avisos.push((
                "sesion",
                Aviso::segun(espanol, (format!("Vuelve a iniciar sesión en {titulo}"), "Abre LUSE e inicia sesión."), (format!("Sign in to {titulo} again"), "Open LUSE and sign in."), 4),
            )),
            _ => {}
        }

        if let Some(reinicio) = d.reinicio.filter(|r| *r <= ahora) {
            let clave = clave_ventana(reinicio);
            if estado.listo.get(nombre).copied() != Some(clave) {
                estado.listo.insert(nombre.clone(), clave);
                if cfg.eventos.listo && !fresh_iniciara(nombre, reinicio, fresh) {
                    avisos.push((
                        "listo",
                        Aviso::segun(espanol, (format!("{titulo} ya está disponible"), "Se restableció tu límite de sesión."), (format!("{titulo} is available again"), "Your session limit has reset."), 3),
                    ));
                }
            }
        }
    }
    estado.iniciado = true;
    avisos
}

pub fn evaluar_uso(datos: &BTreeMap<String, uso::Datos>, ahora: f64) {
    let cfg = config();
    if !cfg.activo {
        return;
    }
    let _candado = rutas::candado("avisos.lock");
    let mut estado: Estado = rutas::leer_como(&rutas::avisos_estado());
    let avisos = decidir_uso(&cfg, &mut estado, datos, &renovar::config(), ahora, es_espanol());
    let _ = rutas::guardar(&rutas::avisos_estado(), &estado);
    for (evento, aviso) in avisos {
        despachar(evento, aviso, true);
    }
}

pub fn proximo_reinicio() -> Option<f64> {
    let cfg = config();
    if !(cfg.activo && cfg.eventos.listo) {
        return None;
    }
    let ahora = rutas::ahora();
    let fresh = renovar::config();
    let datos: BTreeMap<String, uso::Datos> = rutas::leer_como(&rutas::uso());
    datos
        .iter()
        .filter(|(nombre, _)| uso::activa(nombre))
        .filter_map(|(nombre, d)| d.reinicio.filter(|r| *r > ahora && !fresh_iniciara(nombre, *r, &fresh)))
        .reduce(f64::min)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_el_primer_idioma_de_macos() {
        assert_eq!(primer_idioma("(\n    en,\n    \"es-419\"\n)\n"), "en");
        assert_eq!(primer_idioma("(\n    \"es-MX\",\n    en\n)\n"), "es-mx");
    }

    fn datos(sesion: f64, reinicio: f64) -> BTreeMap<String, uso::Datos> {
        BTreeMap::from([(
            "Claude".into(),
            uso::Datos { sesion: Some(sesion), reinicio: Some(reinicio), semana: Some(0.0), reinicio_semana: Some(9000.0), ..Default::default() },
        )])
    }

    #[test]
    fn umbral_no_repite_y_avanza_por_ventana() {
        let cfg = Config { activo: true, ..Config::default() };
        let fresh = renovar::Config::default();
        let mut estado = Estado::default();
        assert!(decidir_uso(&cfg, &mut estado, &datos(85.0, 5000.0), &fresh, 1000.0, true).is_empty());
        assert!(decidir_uso(&cfg, &mut estado, &datos(85.0, 5000.0), &fresh, 1100.0, true).is_empty());
        let avisos = decidir_uso(&cfg, &mut estado, &datos(96.0, 5000.0), &fresh, 1200.0, true);
        assert!(avisos.iter().any(|(evento, aviso)| *evento == "uso" && aviso.titulo.starts_with("Claude") && aviso.titulo.ends_with(" usó el 95 % de la sesión") && aviso.prioridad == 3));
        let avisos = decidir_uso(&cfg, &mut estado, &datos(85.0, 8000.0), &fresh, 5100.0, true);
        assert!(avisos.iter().any(|(evento, aviso)| *evento == "uso" && aviso.titulo.starts_with("Claude") && aviso.titulo.ends_with(" usó el 80 % de la sesión") && aviso.prioridad == 3));
    }

    #[test]
    fn primer_calculo_no_avisa() {
        let cfg = Config { activo: true, ..Config::default() };
        let mut estado = Estado::default();
        let avisos = decidir_uso(&cfg, &mut estado, &datos(100.0, 5000.0), &renovar::Config::default(), 1000.0, true);
        assert!(!avisos.iter().any(|(evento, _)| *evento == "uso"));
    }

    #[test]
    fn listo_se_suprime_si_fresh_lo_inicia() {
        let cfg = Config { activo: true, ..Config::default() };
        let mut fresh = renovar::Config { activo: true, desde: 0, hasta: 24, dias: (0..7).collect(), ..Default::default() };
        fresh.cuentas.insert("Claude".into(), true);
        let mut estado = Estado { iniciado: true, ..Default::default() };
        let avisos = decidir_uso(&cfg, &mut estado, &datos(50.0, 1000.0), &fresh, 1001.0, true);
        assert!(!avisos.iter().any(|(evento, _)| *evento == "listo"));
    }

    #[test]
    fn valida_configuracion() {
        let parcial: Config = serde_json::from_value(json!({"eventos": {"uso": false}})).unwrap();
        assert!(!parcial.eventos.uso);
        assert!(parcial.eventos.estado && parcial.eventos.fresh && parcial.eventos.fallo && parcial.eventos.listo && parcial.eventos.sesion);
        let cfg = validar(
            &json!({"servidor": "https://ntfy.example/", "umbrales": [100, 80, 80, 77], "eventos": {"uso": false}}),
            &Config::default(),
        )
        .unwrap();
        assert_eq!(cfg.servidor, "https://ntfy.example");
        assert_eq!(cfg.umbrales, vec![80, 100]);
        assert!(!cfg.eventos.uso);
        assert!(validar(&json!({"servidor": "ntfy.example"}), &Config::default()).is_err());
        assert!(validar(&json!({"umbrales": "80"}), &Config::default()).is_err());
    }
}
