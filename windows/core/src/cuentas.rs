use crate::{llavero, ping, rutas};
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cuenta {
    pub id: String,
    pub servicio: String,
    pub dir: PathBuf,
    pub activa: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    #[serde(default = "verdadero", skip_serializing_if = "es_verdadero")]
    pub barra: bool,
    #[serde(default, skip_serializing_if = "es_falso")]
    pub creada: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Detalle {
    pub servicio: String,
    pub nombre: String,
    pub original: String,
    pub alias: Option<String>,
    pub iniciales: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan: Option<String>,
    pub sesion: bool,
    pub cli: bool,
    pub activa: bool,
    pub barra: bool,
    pub predeterminada: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct ResultadoAgregar {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mensaje: Option<String>,
}

#[derive(Clone, Default)]
struct Identidad {
    nombre: String,
    plan: Option<String>,
    correo: bool,
}

fn es_falso(valor: &bool) -> bool {
    !*valor
}

fn es_verdadero(valor: &bool) -> bool {
    *valor
}

fn verdadero() -> bool {
    true
}

pub fn dir_predeterminada(servicio: &str) -> PathBuf {
    match servicio {
        "Claude" => std::env::var_os("CLAUDE_CONFIG_DIR")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| rutas::home().join(".claude")),
        _ => std::env::var_os("CODEX_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| rutas::home().join(".codex")),
    }
}

pub fn credenciales(cuenta: &Cuenta) -> PathBuf {
    cuenta.dir.join(if cuenta.servicio == "Claude" { ".credentials.json" } else { "auth.json" })
}

fn servicio_llavero(servicio: &str, dir: &Path) -> Option<String> {
    (cfg!(target_os = "macos") && servicio == "Claude").then(|| llavero::servicio(dir, *dir != rutas::home().join(".claude")))
}

fn credenciales_en(servicio: &str, dir: &Path) -> Option<Value> {
    servicio_llavero(servicio, dir)
        .and_then(|nombre| llavero::leer(&nombre).ok().flatten())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .or_else(|| rutas::leer(&dir.join(if servicio == "Claude" { ".credentials.json" } else { "auth.json" })))
}

pub fn leer_credenciales(cuenta: &Cuenta) -> Option<Value> {
    credenciales_en(&cuenta.servicio, &cuenta.dir)
}

pub fn credenciales_modificadas(cuenta: &Cuenta) -> f64 {
    let llavero = servicio_llavero(&cuenta.servicio, &cuenta.dir).and_then(|nombre| llavero::modificado(&nombre)).unwrap_or(0.0);
    rutas::modificado(&credenciales(cuenta)).max(llavero)
}

fn tiene_sesion_en(servicio: &str, dir: &Path) -> bool {
    let claves = if servicio == "Claude" { ["claudeAiOauth", "accessToken"] } else { ["tokens", "access_token"] };
    credenciales_en(servicio, dir)
        .and_then(|v| v.get(claves[0]).and_then(|v| v.get(claves[1])).and_then(Value::as_str).map(str::to_string))
        .is_some_and(|token| !token.is_empty())
}

pub fn sesion_iniciada(cuenta: &Cuenta) -> bool {
    tiene_sesion_en(&cuenta.servicio, &cuenta.dir)
}

fn candidata(servicio: &str, dir: PathBuf, numero: Option<u32>) -> Cuenta {
    let id = numero.map_or_else(|| servicio.to_string(), |n| format!("{servicio}-{n}"));
    Cuenta { id, servicio: servicio.to_string(), dir, activa: true, alias: None, barra: true, creada: false }
}

fn detectar(home: &Path, predeterminadas: &BTreeMap<String, PathBuf>, servicios: Option<&Value>) -> Vec<Cuenta> {
    let mut cuentas = Vec::new();
    for servicio in ["Claude", "Codex"] {
        let dir = predeterminadas.get(servicio).cloned().unwrap_or_else(|| home.join(if servicio == "Claude" { ".claude" } else { ".codex" }));
        if tiene_sesion_en(servicio, &dir) {
            cuentas.push(candidata(servicio, dir, None));
        }
    }
    let mut adicionales = Vec::new();
    if let Ok(entradas) = fs::read_dir(home) {
        for entrada in entradas.flatten() {
            let nombre = entrada.file_name().to_string_lossy().into_owned();
            for (servicio, prefijo) in [("Claude", ".claude-"), ("Codex", ".codex-")] {
                let Some(numero) = nombre.strip_prefix(prefijo).and_then(|n| n.parse::<u32>().ok()).filter(|n| *n >= 2) else { continue };
                let dir = entrada.path();
                if predeterminadas.values().all(|predeterminada| *predeterminada != dir) && tiene_sesion_en(servicio, &dir) {
                    adicionales.push((servicio.to_string(), numero, dir));
                }
            }
        }
    }
    adicionales.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    cuentas.extend(adicionales.into_iter().map(|(servicio, numero, dir)| candidata(&servicio, dir, Some(numero))));
    if let Some(servicios) = servicios {
        for cuenta in &mut cuentas {
            if servicios.get(&cuenta.servicio).and_then(Value::as_bool) == Some(false) {
                cuenta.activa = false;
            }
        }
    }
    cuentas
}

fn predeterminadas() -> BTreeMap<String, PathBuf> {
    BTreeMap::from([
        ("Claude".to_string(), dir_predeterminada("Claude")),
        ("Codex".to_string(), dir_predeterminada("Codex")),
    ])
}

fn cargar_sin_candado() -> Vec<Cuenta> {
    let ruta = rutas::cuentas();
    if ruta.exists() {
        return rutas::leer_como(&ruta);
    }
    let servicios = rutas::leer(&rutas::servicios());
    let cuentas = detectar(&rutas::home(), &predeterminadas(), servicios.as_ref());
    let _ = rutas::guardar(&ruta, &cuentas);
    let _ = fs::remove_file(rutas::servicios());
    cuentas
}

pub fn lista() -> Vec<Cuenta> {
    let _candado = rutas::candado("cuentas.lock");
    cargar_sin_candado()
}

pub fn buscar(id: &str) -> Option<Cuenta> {
    lista().into_iter().find(|cuenta| cuenta.id == id)
}

pub fn predeterminada(cuenta: &Cuenta) -> bool {
    cuenta.dir == dir_predeterminada(&cuenta.servicio)
}

pub fn variable_necesaria(cuenta: &Cuenta) -> bool {
    cuenta.dir != rutas::home().join(if cuenta.servicio == "Claude" { ".claude" } else { ".codex" })
}

fn identidad_claude(cuenta: &Cuenta) -> Identidad {
    let sesion = leer_credenciales(cuenta).map(|v| v["claudeAiOauth"].clone()).unwrap_or_default();
    let cuenta_sesion = sesion.get("accountUuid").and_then(Value::as_str).filter(|s| !s.is_empty());
    let mut archivos = vec![cuenta.dir.join(".claude.json")];
    if !variable_necesaria(cuenta) {
        archivos.insert(0, rutas::home().join(".claude.json"));
    }
    let oauth = archivos
        .iter()
        .filter_map(|archivo| rutas::leer(archivo).map(|v| v["oauthAccount"].clone()))
        .find(|oauth| oauth.is_object() && cuenta_sesion.is_none_or(|uuid| oauth.get("accountUuid").and_then(Value::as_str) == Some(uuid)))
        .unwrap_or_default();
    let nombre = oauth.get("emailAddress").and_then(Value::as_str).unwrap_or_default().to_string();
    let plan = sesion
        .get("subscriptionType")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(mayuscula_inicial)
        .or_else(|| {
            plan_claude(
                sesion.get("rateLimitTier").or_else(|| oauth.get("organizationRateLimitTier")).and_then(Value::as_str).unwrap_or_default(),
            )
        });
    Identidad { correo: !nombre.is_empty(), nombre, plan }
}

fn mayuscula_inicial(texto: &str) -> String {
    let mut letras = texto.chars();
    letras.next().map(|primera| primera.to_uppercase().chain(letras).collect()).unwrap_or_default()
}

fn plan_claude(nivel: &str) -> Option<String> {
    let nivel = nivel.to_ascii_lowercase();
    if nivel.contains("max") {
        Some("Max".into())
    } else if nivel.contains("pro") {
        Some("Pro".into())
    } else {
        None
    }
}

fn identidad_codex(cuenta: &Cuenta) -> Identidad {
    let Some(token) = rutas::leer(&cuenta.dir.join("auth.json"))
        .and_then(|v| v.get("tokens").and_then(|v| v.get("id_token")).and_then(Value::as_str).map(str::to_string))
    else {
        return Identidad::default();
    };
    let Some(payload) = token.split('.').nth(1) else { return Identidad::default() };
    let Ok(bytes) = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(payload) else { return Identidad::default() };
    let Ok(v) = serde_json::from_slice::<Value>(&bytes) else { return Identidad::default() };
    let nombre_real = v.get("name").and_then(Value::as_str).filter(|s| !s.is_empty());
    let correo = v.get("email").and_then(Value::as_str).filter(|s| !s.is_empty());
    let nombre = correo.or(nombre_real).unwrap_or_default().to_string();
    let plan = v
        .get("https://api.openai.com/auth")
        .and_then(|v| v.get("chatgpt_plan_type"))
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    Identidad { nombre, plan, correo: correo.is_some() }
}

fn numero(cuenta: &Cuenta) -> u32 {
    cuenta.id.rsplit_once('-').and_then(|(_, n)| n.parse().ok()).unwrap_or(1)
}

fn iniciales(identidad: &Identidad, numero: u32) -> String {
    if identidad.nombre.is_empty() {
        return numero.to_string();
    }
    let caracteres: Vec<char> = if identidad.correo || identidad.nombre.contains('@') {
        identidad.nombre.split('@').next().unwrap_or_default().chars().filter(|c| c.is_alphanumeric()).take(2).collect()
    } else {
        let palabras: Vec<&str> = identidad.nombre.split_whitespace().collect();
        if palabras.len() == 1 {
            palabras[0].chars().filter(|c| c.is_alphanumeric()).take(2).collect()
        } else {
            palabras.iter().take(2).filter_map(|palabra| palabra.chars().find(|c| c.is_alphanumeric())).collect()
        }
    };
    let texto = caracteres.into_iter().flat_map(char::to_uppercase).collect::<String>();
    if texto.is_empty() { numero.to_string() } else { texto }
}

fn iniciales_unicas(cuentas: &[Cuenta], identidades: &[Identidad]) -> Vec<String> {
    let mut vistos: HashMap<(String, String), usize> = HashMap::new();
    cuentas
        .iter()
        .zip(identidades)
        .map(|(cuenta, identidad)| {
            let base = iniciales(identidad, numero(cuenta));
            let clave = (cuenta.servicio.clone(), base.clone());
            let repetida = vistos.contains_key(&clave);
            *vistos.entry(clave).or_default() += 1;
            if repetida { format!("{base}{}", numero(cuenta)) } else { base }
        })
        .collect()
}

fn identidad_presentada(cuenta: &Cuenta, mut identidad: Identidad) -> (String, Identidad) {
    let original = if identidad.nombre.is_empty() { cuenta.id.clone() } else { identidad.nombre.clone() };
    if let Some(alias) = &cuenta.alias {
        identidad.nombre = alias.clone();
        identidad.correo = false;
    }
    (original, identidad)
}

pub fn detalles() -> Vec<(String, Detalle)> {
    let cuentas = lista();
    let cfg = crate::renovar::config();
    let identidades_originales: Vec<Identidad> = cuentas
        .iter()
        .map(|cuenta| if cuenta.servicio == "Claude" { identidad_claude(cuenta) } else { identidad_codex(cuenta) })
        .collect();
    let presentadas: Vec<(String, Identidad)> = cuentas
        .iter()
        .zip(identidades_originales)
        .map(|(cuenta, identidad)| identidad_presentada(cuenta, identidad))
        .collect();
    let identidades: Vec<Identidad> = presentadas.iter().map(|(_, identidad)| identidad.clone()).collect();
    let iniciales = iniciales_unicas(&cuentas, &identidades);
    let mut vistas = Vec::new();
    for ((cuenta, (original, identidad)), iniciales) in cuentas.iter().zip(presentadas).zip(iniciales) {
        vistas.push((
            cuenta.id.clone(),
            Detalle {
                servicio: cuenta.servicio.clone(),
                nombre: identidad.nombre,
                original,
                alias: cuenta.alias.clone(),
                iniciales,
                plan: identidad.plan,
                sesion: sesion_iniciada(cuenta),
                cli: ping::binario(&cuenta.servicio, &cfg).is_some(),
                activa: cuenta.activa,
                barra: cuenta.barra,
                predeterminada: predeterminada(cuenta),
            },
        ));
    }
    vistas
}

pub fn json() -> Value {
    Value::Object(detalles().into_iter().map(|(id, detalle)| (id, serde_json::to_value(detalle).unwrap_or(Value::Null))).collect())
}

pub fn activar(cambios: &Value) -> Value {
    let _candado = rutas::candado("cuentas.lock");
    let mut cuentas = cargar_sin_candado();
    for cuenta in &mut cuentas {
        if let Some(activa) = cambios.get(&cuenta.id).and_then(Value::as_bool) {
            cuenta.activa = activa;
        }
    }
    if cuentas.is_empty() || cuentas.iter().any(|cuenta| cuenta.activa) {
        let _ = rutas::guardar(&rutas::cuentas(), &cuentas);
    }
    drop(_candado);
    json()
}

fn alias_normalizado(valor: &str) -> Option<String> {
    let normalizado = valor.split_whitespace().collect::<Vec<_>>().join(" ");
    let alias = normalizado.chars().take(24).collect::<String>().trim().to_string();
    (!alias.is_empty()).then_some(alias)
}

fn aplicar_edicion(cuentas: &mut [Cuenta], cambios: &Value) {
    for cuenta in cuentas {
        let Some(cambio) = cambios.get(&cuenta.id).and_then(Value::as_object) else { continue };
        if let Some(alias) = cambio.get("alias").and_then(Value::as_str) {
            cuenta.alias = alias_normalizado(alias);
        }
        if let Some(barra) = cambio.get("barra").and_then(Value::as_bool) {
            cuenta.barra = barra;
        }
    }
}

pub fn editar(cambios: &Value) -> Value {
    let _candado = rutas::candado("cuentas.lock");
    let mut cuentas = cargar_sin_candado();
    aplicar_edicion(&mut cuentas, cambios);
    let _ = rutas::guardar(&rutas::cuentas(), &cuentas);
    drop(_candado);
    json()
}

fn aplicar_orden(cuentas: &mut [Cuenta], ids: &[String]) {
    let posiciones: HashMap<&str, usize> = ids
        .iter()
        .enumerate()
        .fold(HashMap::new(), |mut posiciones, (indice, id)| {
            posiciones.entry(id.as_str()).or_insert(indice);
            posiciones
        });
    cuentas.sort_by_key(|cuenta| posiciones.get(cuenta.id.as_str()).copied().unwrap_or(ids.len()));
}

pub fn ordenar(ids: &[String]) -> Value {
    let _candado = rutas::candado("cuentas.lock");
    let mut cuentas = cargar_sin_candado();
    aplicar_orden(&mut cuentas, ids);
    let _ = rutas::guardar(&rutas::cuentas(), &cuentas);
    drop(_candado);
    json()
}

pub fn agregar(servicio: &str) -> ResultadoAgregar {
    if !["Claude", "Codex"].contains(&servicio) {
        return ResultadoAgregar { ok: false, id: None, mensaje: Some("servicio inválido".into()) };
    }
    let _candado = rutas::candado("cuentas.lock");
    let mut cuentas = cargar_sin_candado();
    let minuscula = servicio.to_ascii_lowercase();
    let mut numero = 2u32;
    let predeterminada = dir_predeterminada(servicio);
    let (id, dir, creada) = if cuentas.iter().all(|cuenta| cuenta.servicio != servicio || cuenta.dir != predeterminada)
        && !tiene_sesion_en(servicio, &predeterminada)
    {
        (servicio.to_string(), predeterminada, false)
    } else {
        let dir = loop {
            let candidata = rutas::home().join(format!(".{minuscula}-{numero}"));
            if !candidata.exists() && cuentas.iter().all(|cuenta| cuenta.dir != candidata) {
                break candidata;
            }
            numero += 1;
        };
        (format!("{servicio}-{numero}"), dir, true)
    };
    if let Err(error) = fs::create_dir_all(&dir) {
        return ResultadoAgregar { ok: false, id: None, mensaje: Some(error.to_string()) };
    }
    cuentas.push(Cuenta { id: id.clone(), servicio: servicio.into(), dir, activa: true, alias: None, barra: true, creada });
    if let Err(error) = rutas::guardar(&rutas::cuentas(), &cuentas) {
        return ResultadoAgregar { ok: false, id: None, mensaje: Some(error.to_string()) };
    }
    ResultadoAgregar { ok: true, id: Some(id), mensaje: None }
}

fn quitar_clave(ruta: &Path, seccion: Option<&str>, id: &str) {
    let Some(mut valor) = rutas::leer(ruta) else { return };
    let objeto = match seccion {
        Some(seccion) => valor.get_mut(seccion).and_then(Value::as_object_mut),
        None => valor.as_object_mut(),
    };
    if objeto.is_some_and(|objeto| objeto.remove(id).is_some()) {
        let _ = rutas::guardar(ruta, &valor);
    }
}

fn intercambiar_clave(ruta: &Path, seccion: &str, a: &str, b: &str) {
    let Some(mut valor) = rutas::leer(ruta) else { return };
    let Some(objeto) = valor.get_mut(seccion).and_then(Value::as_object_mut) else { return };
    let va = objeto.remove(a);
    let vb = objeto.remove(b);
    if let Some(valor) = vb {
        objeto.insert(a.into(), valor);
    }
    if let Some(valor) = va {
        objeto.insert(b.into(), valor);
    }
    let _ = rutas::guardar(ruta, &valor);
}

fn limpiar_id(id: &str) {
    quitar_clave(&rutas::renovar(), Some("cuentas"), id);
    quitar_clave(&rutas::estado(), Some("cuentas"), id);
    quitar_clave(&rutas::uso(), None, id);
    quitar_clave(&rutas::local(), None, id);
    for seccion in ["uso", "semana", "listo", "sesion"] {
        quitar_clave(&rutas::avisos_estado(), Some(seccion), id);
    }
}

pub fn eliminar(id: &str) -> Value {
    let _candado = rutas::candado("cuentas.lock");
    let mut cuentas = cargar_sin_candado();
    let Some(posicion) = cuentas.iter().position(|cuenta| cuenta.id == id) else {
        drop(_candado);
        return json();
    };
    let cuenta = cuentas.remove(posicion);
    let _ = rutas::guardar(&rutas::cuentas(), &cuentas);
    drop(_candado);
    cerrar_y_borrar(&cuenta, &crate::renovar::config());
    limpiar_id(id);
    json()
}

fn cerrar_y_borrar(cuenta: &Cuenta, cfg: &crate::renovar::Config) {
    ping::cerrar_sesion(cuenta, cfg);
    let _ = fs::remove_file(credenciales(cuenta));
    if let Some(nombre) = servicio_llavero(&cuenta.servicio, &cuenta.dir) {
        let _ = llavero::borrar(&nombre);
    }
    if cuenta.creada && !predeterminada(cuenta) {
        let _ = fs::remove_dir_all(&cuenta.dir);
    }
}

pub fn cerrar_todas(cfg: &crate::renovar::Config) {
    let _candado = rutas::candado("cuentas.lock");
    let mut cuentas = cargar_sin_candado();
    for cuenta in detectar(&rutas::home(), &predeterminadas(), None) {
        if cuentas.iter().all(|otra| otra.servicio != cuenta.servicio || otra.dir != cuenta.dir) {
            cuentas.push(cuenta);
        }
    }
    std::thread::scope(|hilos| {
        for cuenta in &cuentas {
            hilos.spawn(move || cerrar_y_borrar(cuenta, cfg));
        }
    });
    let _ = fs::remove_file(rutas::cuentas());
}

fn leer_opcional(ruta: &Path) -> std::io::Result<Option<Vec<u8>>> {
    match fs::read(ruta) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn leer_objeto(ruta: &Path) -> std::io::Result<Option<Value>> {
    let Some(bytes) = leer_opcional(ruta)? else { return Ok(None) };
    serde_json::from_slice::<Value>(&bytes)
        .ok()
        .filter(Value::is_object)
        .map(Some)
        .ok_or_else(|| std::io::Error::other(format!("{} no es un JSON válido", ruta.display())))
}

fn escribir_opcional(ruta: &Path, contenido: Option<&[u8]>) -> std::io::Result<()> {
    if let Some(contenido) = contenido {
        rutas::escribir(ruta, contenido)
    } else {
        match fs::remove_file(ruta) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }
}

fn intercambiar_archivos(a: &Path, b: &Path) -> std::io::Result<()> {
    let va = leer_opcional(a)?;
    let vb = leer_opcional(b)?;
    escribir_opcional(a, vb.as_deref())?;
    escribir_opcional(b, va.as_deref()).inspect_err(|_| {
        let _ = escribir_opcional(a, va.as_deref());
    })
}

fn ruta_identidad_claude(cuenta: &Cuenta) -> PathBuf {
    if cuenta.dir == rutas::home().join(".claude") { rutas::home().join(".claude.json") } else { cuenta.dir.join(".claude.json") }
}

fn alinear_identidad(cuenta: &Cuenta) {
    if cuenta.servicio != "Claude" || variable_necesaria(cuenta) {
        return;
    }
    let Some(uuid) = leer_credenciales(cuenta).and_then(|v| v["claudeAiOauth"]["accountUuid"].as_str().map(str::to_string)) else {
        return;
    };
    let de = |archivo: &Path| rutas::leer(archivo).map(|v| v["oauthAccount"].clone()).filter(|o| o["accountUuid"].as_str() == Some(uuid.as_str()));
    let global = rutas::home().join(".claude.json");
    if de(&global).is_some() {
        return;
    }
    let Some(oauth) = de(&cuenta.dir.join(".claude.json")) else { return };
    let mut v = rutas::leer(&global).filter(Value::is_object).unwrap_or_else(|| json!({}));
    v["oauthAccount"] = oauth;
    let _ = rutas::guardar(&global, &v);
}

fn intercambiar_oauth(a: &Path, b: &Path) -> std::io::Result<()> {
    let previo_a = leer_objeto(a)?;
    let previo_b = leer_objeto(b)?;
    let mut va = previo_a.clone().unwrap_or_else(|| json!({}));
    let mut vb = previo_b.clone().unwrap_or_else(|| json!({}));
    let (Some(oa), Some(ob)) = (va.as_object_mut(), vb.as_object_mut()) else { return Ok(()) };
    let (cuenta_a, cuenta_b) = (oa.remove("oauthAccount"), ob.remove("oauthAccount"));
    if let Some(oauth) = cuenta_b {
        oa.insert("oauthAccount".into(), oauth);
    }
    if let Some(oauth) = cuenta_a {
        ob.insert("oauthAccount".into(), oauth);
    }
    let escribir = |ruta: &Path, previo: &Option<Value>, nuevo: &Value| -> std::io::Result<bool> {
        if previo.is_none() && nuevo.as_object().is_some_and(|o| o.is_empty()) {
            return Ok(false);
        }
        rutas::guardar(ruta, nuevo).map(|()| true)
    };
    let escrito_a = escribir(a, &previo_a, &va)?;
    escribir(b, &previo_b, &vb).map(|_| ()).inspect_err(|_| {
        if escrito_a {
            let _ = match &previo_a {
                Some(previo) => rutas::guardar(a, previo),
                None => fs::remove_file(a),
            };
        }
    })
}

fn intercambiar_credenciales(a: &Cuenta, b: &Cuenta) -> std::io::Result<()> {
    intercambiar_archivos(&credenciales(a), &credenciales(b))?;
    if a.servicio != "Claude" {
        return Ok(());
    }
    let llaveros = servicio_llavero(&a.servicio, &a.dir).zip(servicio_llavero(&b.servicio, &b.dir));
    let deshacer = |llavero_cambiado: bool| {
        if let Some((la, lb)) = llaveros.as_ref().filter(|_| llavero_cambiado) {
            let _ = llavero::intercambiar(la, lb);
        }
        let _ = intercambiar_archivos(&credenciales(a), &credenciales(b));
    };
    if let Some((la, lb)) = &llaveros {
        if let Err(error) = llavero::intercambiar(la, lb) {
            deshacer(false);
            return Err(error);
        }
    }
    intercambiar_oauth(&ruta_identidad_claude(a), &ruta_identidad_claude(b)).inspect_err(|_| deshacer(true))
}

fn promover_a_predeterminada(cuentas: &mut [Cuenta], posicion: usize, dir: PathBuf) -> std::io::Result<()> {
    let cuenta = cuentas[posicion].clone();
    let mut destino = cuenta.clone();
    destino.dir = dir.clone();
    intercambiar_credenciales(&destino, &cuenta)?;
    cuentas[posicion].dir = dir;
    cuentas[posicion].creada = false;
    Ok(())
}

fn procesos_en_ejecucion(servicio: &str) -> bool {
    use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
    let Ok(mut sistema) = System::new() else { return true };
    let datos = ProcessRefreshKind::nothing().with_exe(UpdateKind::Always).with_cmd(UpdateKind::Always);
    sistema.refresh_processes_specifics(ProcessesToUpdate::All, true, datos);
    let base = servicio.to_ascii_lowercase();
    sistema.processes().values().any(|proceso| {
        let nombre = proceso.name().to_string_lossy().to_ascii_lowercase();
        let nombre = nombre.strip_suffix(".exe").unwrap_or(&nombre);
        let ruta = proceso.exe().map(|r| r.to_string_lossy().to_ascii_lowercase().replace('\\', "/")).unwrap_or_default();
        let linea = proceso.cmd().iter().map(|a| a.to_string_lossy().replace('\\', "/")).collect::<Vec<_>>().join(" ");
        es_cli(&base, nombre, &ruta, &linea)
    })
}

fn es_cli(base: &str, nombre: &str, ruta: &str, linea: &str) -> bool {
    let paquete = if base == "claude" { "@anthropic-ai/claude-code" } else { "@openai/codex" };
    let escritorio = ["/anthropicclaude/", "/windowsapps/claude_", "/claude/claude-code/", "/claude.app/"];
    let nativa = base == "claude" && ruta.contains("/share/claude/versions/");
    (nombre == base && !escritorio.iter().any(|parte| ruta.contains(parte))) || nativa || (nombre == "node" && linea.contains(paquete))
}

pub fn usar(id: &str) -> Result<Value, String> {
    let _candado = rutas::candado("cuentas.lock");
    let mut cuentas = cargar_sin_candado();
    let posicion = cuentas.iter().position(|cuenta| cuenta.id == id).ok_or_else(|| "cuenta no encontrada".to_string())?;
    let cuenta = cuentas[posicion].clone();
    if predeterminada(&cuenta) {
        return Err("la cuenta ya es predeterminada".into());
    }
    let posicion_predeterminada = cuentas.iter().position(|otra| otra.servicio == cuenta.servicio && predeterminada(otra));
    if procesos_en_ejecucion(&cuenta.servicio) {
        return Err(format!("Cierra {} antes de cambiar de cuenta", if cuenta.servicio == "Claude" { "Claude Code" } else { "Codex" }));
    }
    if let Some(posicion_predeterminada) = posicion_predeterminada {
        let predeterminada = cuentas[posicion_predeterminada].clone();
        alinear_identidad(&predeterminada);
        intercambiar_credenciales(&predeterminada, &cuenta).map_err(|e| e.to_string())?;
        intercambiar_configuracion(&mut cuentas, posicion, posicion_predeterminada);
        intercambiar_clave(&rutas::renovar(), "cuentas", &cuenta.id, &predeterminada.id);
        intercambiar_clave(&rutas::estado(), "cuentas", &cuenta.id, &predeterminada.id);
        quitar_clave(&rutas::uso(), None, &predeterminada.id);
        quitar_clave(&rutas::local(), None, &predeterminada.id);
    } else {
        promover_a_predeterminada(&mut cuentas, posicion, dir_predeterminada(&cuenta.servicio)).map_err(|e| e.to_string())?;
    }
    quitar_clave(&rutas::uso(), None, &cuenta.id);
    quitar_clave(&rutas::local(), None, &cuenta.id);
    rutas::guardar(&rutas::cuentas(), &cuentas).map_err(|e| e.to_string())?;
    drop(_candado);
    Ok(json())
}

fn intercambiar_configuracion(cuentas: &mut [Cuenta], a: usize, b: usize) {
    let activa = cuentas[a].activa;
    let alias = cuentas[a].alias.clone();
    let barra = cuentas[a].barra;
    cuentas[a].activa = cuentas[b].activa;
    cuentas[a].alias = cuentas[b].alias.clone();
    cuentas[a].barra = cuentas[b].barra;
    cuentas[b].activa = activa;
    cuentas[b].alias = alias;
    cuentas[b].barra = barra;
}

pub fn id_para_dir(servicio: &str, dir: &Path) -> Option<String> {
    lista().into_iter().find(|cuenta| cuenta.servicio == servicio && cuenta.dir == dir).map(|cuenta| cuenta.id)
}

pub fn titulo(id: &str) -> String {
    detalles()
        .into_iter()
        .find(|(cuenta, _)| cuenta == id)
        .map(|(_, detalle)| {
            let multiples = lista().into_iter().filter(|cuenta| cuenta.activa && cuenta.servicio == detalle.servicio).count() > 1;
            if multiples { format!("{} · {}", detalle.servicio, detalle.iniciales) } else { detalle.servicio }
        })
        .unwrap_or_else(|| id.to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn distingue_cli_de_claude_desktop() {
        assert!(super::es_cli("claude", "claude", "/home/a/.local/bin/claude", ""));
        assert!(!super::es_cli("claude", "claude", "c:/users/a/appdata/local/anthropicclaude/app-1/claude.exe", ""));
        assert!(!super::es_cli("claude", "claude", "/applications/claude.app/contents/macos/claude", ""));
        assert!(super::es_cli("claude", "2.1.348", "/users/a/.local/share/claude/versions/2.1.348", ""));
        assert!(super::es_cli("claude", "node", "", "node C:/npm/node_modules/@anthropic-ai/claude-code/cli.js"));
        assert!(super::es_cli("codex", "node", "", "node /usr/lib/node_modules/@openai/codex/bin/codex.js"));
        assert!(!super::es_cli("codex", "node", "", "node server.js"));
    }

    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporal(nombre: &str) -> PathBuf {
        let n = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let ruta = std::env::temp_dir().join(format!("luse-{nombre}-{}-{n}", std::process::id()));
        fs::create_dir_all(&ruta).unwrap();
        ruta
    }

    fn escribir(ruta: &Path, valor: &Value) {
        fs::create_dir_all(ruta.parent().unwrap()).unwrap();
        fs::write(ruta, serde_json::to_vec(valor).unwrap()).unwrap();
    }

    #[test]
    fn detecta_y_migra_servicios() {
        let home = temporal("detectar");
        escribir(&home.join(".claude/.credentials.json"), &json!({"claudeAiOauth": {"accessToken": "a"}}));
        escribir(&home.join(".codex-2/auth.json"), &json!({"tokens": {"access_token": "b"}}));
        let predeterminadas = BTreeMap::from([
            ("Claude".into(), home.join(".claude")),
            ("Codex".into(), home.join(".codex")),
        ]);
        let cuentas = detectar(&home, &predeterminadas, Some(&json!({"Claude": false, "Codex": true})));
        assert_eq!(cuentas.iter().map(|c| (&c.id, c.activa)).collect::<Vec<_>>(), vec![(&"Claude".into(), false), (&"Codex-2".into(), true)]);
        let _ = fs::remove_dir_all(home);
    }

    #[test]
    fn genera_iniciales_y_resuelve_colision() {
        let identidad = Identidad { nombre: "Aleff Espinosa".into(), ..Default::default() };
        assert_eq!(iniciales(&identidad, 1), "AE");
        let correo = Identidad { nombre: "a.leff@example.com".into(), correo: true, ..Default::default() };
        assert_eq!(iniciales(&correo, 2), "AL");
        assert_eq!(iniciales(&Identidad::default(), 3), "3");
        let cuentas = vec![candidata("Claude", PathBuf::from("a"), None), candidata("Claude", PathBuf::from("b"), Some(2))];
        let identidades = vec![
            Identidad { nombre: "Aleff Espinosa".into(), ..Default::default() },
            Identidad { nombre: "Ana Estevez".into(), ..Default::default() },
        ];
        assert_eq!(iniciales_unicas(&cuentas, &identidades), vec!["AE", "AE2"]);
    }

    #[test]
    fn identidad_usa_el_correo_de_la_sesion_guardada() {
        let dir = temporal("identidad");
        let cuenta = candidata("Claude", dir.join(".claude-2"), Some(2));
        escribir(&cuenta.dir.join(".credentials.json"), &json!({"claudeAiOauth": {"accessToken": "a", "accountUuid": "uno", "subscriptionType": "team"}}));
        escribir(&cuenta.dir.join(".claude.json"), &json!({"oauthAccount": {"accountUuid": "uno", "emailAddress": "ana@example.com", "displayName": "Ana"}}));
        let identidad = identidad_claude(&cuenta);
        assert_eq!((identidad.nombre.as_str(), identidad.plan.as_deref(), identidad.correo), ("ana@example.com", Some("Team"), true));
        assert_eq!(iniciales(&identidad, 2), "AN");
        escribir(&cuenta.dir.join(".claude.json"), &json!({"oauthAccount": {"accountUuid": "otra", "emailAddress": "otra@example.com"}}));
        assert_eq!(identidad_claude(&cuenta).nombre, "");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn traduce_nivel_de_claude() {
        assert_eq!(plan_claude("default_claude_max_20x").as_deref(), Some("Max"));
        assert_eq!(plan_claude("default_claude_pro").as_deref(), Some("Pro"));
        assert_eq!(plan_claude("default_raven"), None);
    }

    #[test]
    fn genera_iniciales_desde_alias() {
        let mut cuenta = candidata("Claude", PathBuf::from("a"), None);
        cuenta.alias = Some("Aleff trabajo".into());
        let (original, identidad) = identidad_presentada(
            &cuenta,
            Identidad { nombre: "aleff@example.com".into(), correo: true, ..Default::default() },
        );
        assert_eq!(original, "aleff@example.com");
        assert_eq!(identidad.nombre, "Aleff trabajo");
        assert_eq!(iniciales(&identidad, 1), "AT");
        cuenta.alias = Some("Personal".into());
        let (_, identidad) = identidad_presentada(&cuenta, Identidad::default());
        assert_eq!(iniciales(&identidad, 1), "PE");
    }

    #[test]
    fn ordena_ids_y_conserva_faltantes() {
        let mut cuentas = vec![
            candidata("Claude", PathBuf::from("a"), None),
            candidata("Codex", PathBuf::from("b"), None),
            candidata("Claude", PathBuf::from("c"), Some(2)),
        ];
        aplicar_orden(&mut cuentas, &["Claude-2".into(), "desconocida".into()]);
        assert_eq!(cuentas.iter().map(|cuenta| cuenta.id.as_str()).collect::<Vec<_>>(), vec!["Claude-2", "Claude", "Codex"]);
    }

    #[test]
    fn usar_intercambia_alias_y_barra() {
        let mut cuentas = vec![candidata("Claude", PathBuf::from("a"), None), candidata("Claude", PathBuf::from("b"), Some(2))];
        cuentas[0].activa = false;
        cuentas[0].alias = Some("Trabajo".into());
        cuentas[0].barra = false;
        cuentas[1].alias = Some("Personal".into());
        intercambiar_configuracion(&mut cuentas, 0, 1);
        assert_eq!((cuentas[0].activa, cuentas[0].alias.as_deref(), cuentas[0].barra), (true, Some("Personal"), true));
        assert_eq!((cuentas[1].activa, cuentas[1].alias.as_deref(), cuentas[1].barra), (false, Some("Trabajo"), false));
    }

    #[test]
    fn usar_promueve_cuenta_sin_predeterminada() {
        let home = temporal("promover");
        let origen = home.join(".claude-2");
        let destino = home.join(".claude");
        escribir(&origen.join(".credentials.json"), &json!({"claudeAiOauth": {"accessToken": "token"}}));
        escribir(&origen.join(".claude.json"), &json!({"oauthAccount": {"displayName": "Cuenta"}}));
        let mut cuentas = vec![candidata("Claude", origen.clone(), Some(2))];
        promover_a_predeterminada(&mut cuentas, 0, destino.clone()).unwrap();
        assert_eq!(cuentas[0].dir, destino);
        assert!(!cuentas[0].creada);
        assert_eq!(rutas::leer(&cuentas[0].dir.join(".credentials.json")).unwrap()["claudeAiOauth"]["accessToken"], "token");
        assert_eq!(rutas::leer(&cuentas[0].dir.join(".claude.json")).unwrap()["oauthAccount"]["displayName"], "Cuenta");
        assert!(!origen.join(".credentials.json").exists());
        let _ = fs::remove_dir_all(home);
    }

    #[test]
    fn ids_predeterminados_son_compatibles() {
        assert_eq!(candidata("Claude", PathBuf::from("a"), None).id, "Claude");
        assert_eq!(candidata("Codex", PathBuf::from("b"), None).id, "Codex");
        assert_eq!(candidata("Claude", PathBuf::from("c"), Some(2)).id, "Claude-2");
    }

    #[test]
    fn intercambia_archivos_temporales() {
        let dir = temporal("intercambiar");
        let a = dir.join("a.json");
        let b = dir.join("b.json");
        fs::write(&a, "a").unwrap();
        fs::write(&b, "b").unwrap();
        intercambiar_archivos(&a, &b).unwrap();
        assert_eq!(fs::read_to_string(&a).unwrap(), "b");
        assert_eq!(fs::read_to_string(&b).unwrap(), "a");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn mueve_archivo_si_el_otro_no_existe() {
        let dir = temporal("mover");
        let a = dir.join("a.json");
        let b = dir.join("b.json");
        fs::write(&a, "a").unwrap();
        intercambiar_archivos(&a, &b).unwrap();
        assert!(!a.exists());
        assert_eq!(fs::read_to_string(&b).unwrap(), "a");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn no_toca_identidad_si_el_json_es_invalido() {
        let dir = temporal("oauth-invalido");
        let a = dir.join("a.json");
        let b = dir.join("b.json");
        fs::write(&a, "{roto").unwrap();
        escribir(&b, &json!({"oauthAccount": {"emailAddress": "b@x"}, "tema": 1}));
        assert!(intercambiar_oauth(&a, &b).is_err());
        assert_eq!(fs::read_to_string(&a).unwrap(), "{roto");
        assert_eq!(rutas::leer(&b).unwrap()["oauthAccount"]["emailAddress"], "b@x");
        fs::write(&a, "null").unwrap();
        assert!(intercambiar_oauth(&a, &b).is_err());
        let _ = fs::remove_dir_all(dir);
    }

    #[cfg(unix)]
    #[test]
    fn credenciales_quedan_privadas() {
        use std::os::unix::fs::PermissionsExt;
        let dir = temporal("permisos");
        let a = dir.join(".credentials.json");
        let b = dir.join("otra.json");
        fs::write(&b, "b").unwrap();
        intercambiar_archivos(&a, &b).unwrap();
        assert_eq!(fs::metadata(&a).unwrap().permissions().mode() & 0o777, 0o600);
        fs::set_permissions(&a, fs::Permissions::from_mode(0o640)).unwrap();
        rutas::escribir(&a, b"c").unwrap();
        assert_eq!(fs::metadata(&a).unwrap().permissions().mode() & 0o777, 0o640);
        let _ = fs::remove_dir_all(dir);
    }
}
