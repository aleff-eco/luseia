use crate::{rutas, uso};
use serde_json::{json, Value};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn settings() -> PathBuf {
    rutas::claude_dir().join("settings.json")
}

fn comando(exe: &Path) -> String {
    format!("\"{}\" --statusline", exe.to_string_lossy().replace('\\', "/"))
}

fn es_nuestro(actual: &Value) -> bool {
    actual["command"]
        .as_str()
        .is_some_and(|c| c.contains(" --statusline") && c.to_lowercase().contains("luse"))
}

fn leer_settings() -> io::Result<Value> {
    match fs::read(settings()) {
        Ok(b) => serde_json::from_slice(&b).map_err(|_| io::Error::other("settings.json inválido")),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(json!({})),
        Err(e) => Err(e),
    }
}

fn escribir_settings(cfg: &Value) -> io::Result<()> {
    rutas::escribir(&settings(), (serde_json::to_string_pretty(cfg)? + "\n").as_bytes())
}

pub fn ejecutable() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let cli = exe.with_file_name(if cfg!(windows) { "luse-cli.exe" } else { "luse-cli" });
    Some(if cli.is_file() { cli } else { exe })
}

pub fn actualizar(exe: &Path) -> io::Result<()> {
    if es_nuestro(&leer_settings()?["statusLine"]) {
        instalar(exe)?;
    }
    Ok(())
}

pub fn instalar(exe: &Path) -> io::Result<()> {
    let mut cfg = leer_settings()?;
    let actual = cfg.get("statusLine").cloned().unwrap_or(Value::Null);
    let mut cmd = comando(exe);
    if es_nuestro(&actual) {
        let previo = actual["command"].as_str().unwrap_or_default();
        cmd += previo.split_once(" --statusline").map_or("", |(_, resto)| resto);
        if cmd == previo {
            return Ok(());
        }
    } else {
        rutas::guardar(&rutas::statusline_respaldo(), &json!({"statusLine": actual}))?;
        if let Some(previo) = actual["command"].as_str() {
            cmd += &format!(" -- '{}'", previo.replace('\'', "'\\''"));
        }
    }
    let mut nuevo = if actual.is_object() { actual } else { json!({}) };
    nuevo["type"] = json!("command");
    nuevo["command"] = json!(cmd);
    cfg["statusLine"] = nuevo;
    escribir_settings(&cfg)
}

pub fn desinstalar() -> io::Result<()> {
    let mut cfg = leer_settings()?;
    if !es_nuestro(&cfg["statusLine"]) {
        return Ok(());
    }
    let anterior = rutas::leer(&rutas::statusline_respaldo()).map(|v| v["statusLine"].clone()).unwrap_or(Value::Null);
    if !anterior.is_null() {
        cfg["statusLine"] = anterior;
    } else if let Some(o) = cfg.as_object_mut() {
        o.remove("statusLine");
    }
    let _ = fs::remove_file(rutas::statusline_respaldo());
    escribir_settings(&cfg)
}

pub fn ejecutar(args: &[String]) -> i32 {
    let mut entrada = String::new();
    let _ = io::stdin().read_to_string(&mut entrada);
    if let Ok(j) = serde_json::from_str::<Value>(&entrada) {
        let visto = j["transcript_path"].as_str().map(|t| rutas::modificado(Path::new(t))).filter(|t| *t > 0.0);
        uso::recibir(&j["rate_limits"], visto);
    }
    let Some(i) = args.iter().position(|a| a == "--") else { return 0 };
    let resto = &args[i + 1..];
    let Some(primero) = resto.first() else { return 0 };
    let mut cmd = if resto.len() == 1 {
        let mut c = Command::new("bash");
        c.arg("-c").arg(primero);
        c
    } else {
        let mut c = Command::new(primero);
        c.args(&resto[1..]);
        c
    };
    let hijo = cmd.stdin(Stdio::piped()).spawn().or_else(|_| {
        let mut c = Command::new("cmd");
        c.arg("/C").args(resto).stdin(Stdio::piped()).spawn()
    });
    let Ok(mut hijo) = hijo else { return 1 };
    if let Some(mut stdin) = hijo.stdin.take() {
        let _ = stdin.write_all(entrada.as_bytes());
    }
    hijo.wait().ok().and_then(|s| s.code()).unwrap_or(1)
}
