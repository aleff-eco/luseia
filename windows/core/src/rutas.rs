use serde_json::Value;
use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn home() -> PathBuf {
    dirs::home_dir().unwrap_or_default()
}

pub fn exe() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    Some(if cfg!(windows) { exe } else { fs::canonicalize(&exe).unwrap_or(exe) })
}

pub fn config() -> PathBuf {
    dirs::config_dir().unwrap_or_else(home).join("luse")
}

pub fn cache() -> PathBuf {
    dirs::cache_dir().unwrap_or_else(home).join("luse")
}

fn entorno_o(variable: &str, defecto: &str) -> PathBuf {
    std::env::var_os(variable)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(defecto))
}

pub fn claude_dir() -> PathBuf {
    entorno_o("CLAUDE_CONFIG_DIR", ".claude")
}

pub fn renovar() -> PathBuf {
    config().join("renovar.json")
}

pub fn preferencias() -> PathBuf {
    config().join("ui.json")
}

pub fn servicios() -> PathBuf {
    config().join("servicios.json")
}

pub fn cuentas() -> PathBuf {
    config().join("cuentas.json")
}

pub fn avisos() -> PathBuf {
    config().join("avisos.json")
}

pub fn avisos_estado() -> PathBuf {
    cache().join("avisos.json")
}

pub fn tapa() -> PathBuf {
    config().join("tapa.json")
}

pub fn statusline_respaldo() -> PathBuf {
    config().join("statusline.json")
}

pub fn estado() -> PathBuf {
    cache().join("renovar.json")
}

pub fn uso() -> PathBuf {
    cache().join("uso.json")
}

pub fn local() -> PathBuf {
    cache().join("claude-code.json")
}

pub fn ping() -> PathBuf {
    cache().join("ping")
}

pub fn ahora() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0)
}

pub fn modificado(ruta: &Path) -> f64 {
    fs::metadata(ruta)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

pub fn leer(ruta: &Path) -> Option<Value> {
    serde_json::from_slice(&fs::read(ruta).ok()?).ok()
}

pub fn leer_como<T: serde::de::DeserializeOwned + Default>(ruta: &Path) -> T {
    leer(ruta).and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default()
}

pub fn guardar<T: serde::Serialize>(ruta: &Path, datos: &T) -> std::io::Result<()> {
    escribir(ruta, &serde_json::to_vec(datos)?)
}

pub fn escribir(ruta: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(dir) = ruta.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = ruta.with_extension(format!("{}.tmp", std::process::id()));
    let mut opciones = OpenOptions::new();
    opciones.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        opciones.mode(fs::metadata(ruta).map(|m| m.permissions().mode() & 0o777).unwrap_or(0o600));
    }
    let resultado = opciones.open(&tmp).and_then(|mut f| f.write_all(bytes)).and_then(|()| fs::rename(&tmp, ruta));
    if resultado.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    resultado
}

pub fn candado(nombre: &str) -> Option<File> {
    fs::create_dir_all(cache()).ok()?;
    let archivo = OpenOptions::new().create(true).truncate(false).write(true).open(cache().join(nombre)).ok()?;
    archivo.lock().ok()?;
    Some(archivo)
}

pub fn intentar_candado(nombre: &str) -> Option<File> {
    fs::create_dir_all(cache()).ok()?;
    let archivo = OpenOptions::new().create(true).truncate(false).write(true).open(cache().join(nombre)).ok()?;
    archivo.try_lock().ok()?;
    Some(archivo)
}
