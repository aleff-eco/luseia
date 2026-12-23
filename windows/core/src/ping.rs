use crate::renovar::Config;
use crate::{cuentas, rutas, uso};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::io::{self, Read};
use std::process::{Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Resultado {
    pub ok: bool,
    pub reinicio: Option<f64>,
    pub tokens: Option<u64>,
    pub error: Option<String>,
}

fn candidatos(nombre: &str) -> Vec<String> {
    let base = if nombre == "Claude" { "claude" } else { "codex" };
    if cfg!(windows) {
        vec![format!("{base}.exe"), format!("{base}.cmd")]
    } else {
        vec![base.to_string()]
    }
}

fn carpetas() -> Vec<PathBuf> {
    let home = rutas::home();
    let mut v: Vec<PathBuf> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    v.extend([".local/bin", ".claude/local", ".npm-global/bin", ".bun/bin", ".volta/bin"].map(|p| home.join(p)));
    if let Some(appdata) = std::env::var_os("APPDATA") {
        v.push(PathBuf::from(appdata).join("npm"));
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
        v.extend([local.join("Programs").join("claude"), local.join("Microsoft").join("WinGet").join("Links")]);
    }
    if let Some(programas) = std::env::var_os("ProgramFiles") {
        v.push(PathBuf::from(programas).join("nodejs"));
    }
    v.push(home.join("scoop").join("shims"));
    if !cfg!(windows) {
        v.extend(["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"].map(PathBuf::from));
    }
    v
}

const CODEX_SIN: [&str; 21] = [
    "apps", "browser_use", "browser_use_external", "computer_use", "image_generation", "multi_agent", "plugins",
    "shell_tool", "unified_exec", "view_image", "goals", "hooks", "skill_search", "tool_suggest", "in_app_browser",
    "mentions_v2", "sleep_tool", "collaboration_modes", "guardian_approval", "remote_plugin", "realtime_conversation",
];

fn variable(cuenta: &cuentas::Cuenta) -> &'static str {
    if cuenta.servicio == "Claude" { "CLAUDE_CONFIG_DIR" } else { "CODEX_HOME" }
}

fn entorno_cuenta(cmd: &mut Command, cuenta: &cuentas::Cuenta) {
    if cuentas::variable_necesaria(cuenta) {
        cmd.env(variable(cuenta), &cuenta.dir);
    } else {
        cmd.env_remove(variable(cuenta));
    }
}

#[cfg(windows)]
fn powershell_visible(guion: &str, cuenta: Option<&cuentas::Cuenta>) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoLogo", "-NoExit", "-Command", guion]);
    if let Some(cuenta) = cuenta {
        entorno_cuenta(&mut cmd, cuenta);
    }
    cmd.creation_flags(0x0000_0010).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(windows)]
pub fn iniciar_sesion(id: &str, cfg: &Config) -> Result<(), String> {
    let cuenta = cuentas::buscar(id).ok_or("cuenta")?;
    let _ = binario(&cuenta.servicio, cfg).ok_or("cli")?;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    powershell_visible(&format!("& {} --login {}", literal(&exe.to_string_lossy()), literal(id)), None)
}

#[cfg(target_os = "macos")]
pub fn iniciar_sesion(id: &str, cfg: &Config) -> Result<(), String> {
    let cuenta = cuentas::buscar(id).ok_or("cuenta")?;
    let _ = binario(&cuenta.servicio, cfg).ok_or("cli")?;
    let exe = rutas::exe().ok_or("exe")?;
    terminal_mac(&format!("exec {} --login {}", sh(&exe.to_string_lossy()), sh(id)))
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn iniciar_sesion(_id: &str, _cfg: &Config) -> Result<(), String> {
    Err("en Linux el inicio de sesión lo abre luse".into())
}

fn sh(texto: &str) -> String {
    format!("'{}'", texto.replace('\'', "'\\''"))
}

fn entorno_sh(cuenta: &cuentas::Cuenta, ruta: &std::path::Path) -> String {
    let entorno = if cuentas::variable_necesaria(cuenta) {
        format!("export {}={}", variable(cuenta), sh(&cuenta.dir.to_string_lossy()))
    } else {
        format!("unset {}", variable(cuenta))
    };
    let carpeta = ruta.parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    format!("{entorno}\nexport PATH={}:\"$PATH\"", sh(&carpeta))
}

pub fn entorno_terminal(cuenta: &cuentas::Cuenta, ruta: &std::path::Path) -> String {
    if cfg!(windows) { entorno_powershell(cuenta, ruta) } else { entorno_sh(cuenta, ruta) }
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn guion_sh(cuenta: &cuentas::Cuenta, ruta: &std::path::Path, titulo: &str) -> String {
    format!(
        "{}\nprintf '\\033]0;%s\\007' {}\nprintf '%s\\n' {}\nexec {}",
        entorno_sh(cuenta, ruta),
        sh(titulo),
        sh(&format!("{titulo} · {}", cuenta.dir.to_string_lossy())),
        sh(&ruta.to_string_lossy())
    )
}

#[cfg(target_os = "macos")]
fn terminal_mac(guion: &str) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let dir = rutas::cache().join("terminal");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let ruta = dir.join(format!("{}-{}.command", std::process::id(), (rutas::ahora() * 1000.0) as u64));
    std::fs::write(&ruta, format!("#!/bin/sh\nrm -f \"$0\"\n{guion}\n")).map_err(|e| e.to_string())?;
    std::fs::set_permissions(&ruta, std::fs::Permissions::from_mode(0o700)).map_err(|e| e.to_string())?;
    let estado = Command::new("/usr/bin/open").args(["-a", "Terminal"]).arg(&ruta).status().map_err(|e| e.to_string())?;
    if estado.success() {
        Ok(())
    } else {
        let _ = std::fs::remove_file(&ruta);
        Err("Terminal no se abrió".into())
    }
}

fn literal(texto: &str) -> String {
    format!("'{}'", texto.replace('\'', "''"))
}

pub fn entorno_powershell(cuenta: &cuentas::Cuenta, ruta: &std::path::Path) -> String {
    let variable = variable(cuenta);
    let entorno = if cuentas::variable_necesaria(cuenta) {
        format!("$env:{variable} = {}", literal(&cuenta.dir.to_string_lossy()))
    } else {
        format!("Remove-Item Env:{variable} -ErrorAction SilentlyContinue")
    };
    let carpeta = ruta.parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    format!("{entorno}; $env:Path = {} + ';' + $env:Path", literal(&carpeta))
}

pub fn abrir_terminal(id: &str, cfg: &Config) -> Result<(), String> {
    let cuenta = cuentas::buscar(id).ok_or("cuenta")?;
    let ruta = binario(&cuenta.servicio, cfg).ok_or("cli")?;
    let titulo = cuentas::titulo(id);
    lanzar_terminal(&cuenta, &ruta, &titulo)
}

#[cfg_attr(not(windows), allow(dead_code))]
fn guion_terminal(cuenta: &cuentas::Cuenta, ruta: &std::path::Path, titulo: &str) -> String {
    let titulo = titulo.replace('"', "");
    format!(
        "{}; $Host.UI.RawUI.WindowTitle = {}; Write-Host {}; & {}",
        entorno_powershell(cuenta, ruta),
        literal(&titulo),
        literal(&format!("{titulo} · {}", cuenta.dir.to_string_lossy())),
        literal(&ruta.to_string_lossy())
    )
}

#[cfg(windows)]
fn lanzar_terminal(cuenta: &cuentas::Cuenta, ruta: &std::path::Path, titulo: &str) -> Result<(), String> {
    powershell_visible(&guion_terminal(cuenta, ruta, titulo), Some(cuenta))
}

#[cfg(target_os = "macos")]
fn lanzar_terminal(cuenta: &cuentas::Cuenta, ruta: &std::path::Path, titulo: &str) -> Result<(), String> {
    terminal_mac(&guion_sh(cuenta, ruta, titulo))
}

#[cfg(not(any(windows, target_os = "macos")))]
fn lanzar_terminal(_cuenta: &cuentas::Cuenta, _ruta: &std::path::Path, _titulo: &str) -> Result<(), String> {
    Err("en Linux la terminal la abre luse".into())
}

pub const INSTALAR: [(&str, &str); 2] = [
    ("Claude", "https://docs.anthropic.com/en/docs/claude-code/setup"),
    ("Codex", "https://github.com/openai/codex"),
];

pub fn binario(nombre: &str, cfg: &Config) -> Option<PathBuf> {
    if let Some(ruta) = cfg.rutas.get(nombre).map(PathBuf::from).filter(|r| r.is_file()) {
        return Some(ruta);
    }
    let nombres = candidatos(nombre);
    carpetas().into_iter().flat_map(|c| nombres.iter().map(move |n| c.join(n))).find(|r| r.is_file())
}

pub fn login(id: &str, cfg: &Config) -> Result<i32, String> {
    let cuenta = cuentas::buscar(id).ok_or_else(|| "cuenta no encontrada".to_string())?;
    let ruta = binario(&cuenta.servicio, cfg).ok_or_else(|| "cli".to_string())?;
    let mut cmd = Command::new(&ruta);
    entorno_cuenta(&mut cmd, &cuenta);
    if cuenta.servicio == "Claude" {
        cmd.args(["auth", "login"]);
    } else {
        cmd.args(["login", "--device-auth"]);
    }
    cmd.status().map(|status| status.code().unwrap_or(1)).map_err(|e| e.to_string())
}

pub fn cerrar_sesion(cuenta: &cuentas::Cuenta, cfg: &Config) {
    let Some(ruta) = binario(&cuenta.servicio, cfg) else { return };
    let mut cmd = Command::new(&ruta);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    entorno_cuenta(&mut cmd, cuenta);
    if cuenta.servicio == "Claude" {
        cmd.args(["auth", "logout"]);
    } else {
        cmd.arg("logout");
    }
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    let _ = ejecutar(cmd, Duration::from_secs(15));
}

fn eventos(salida: &str) -> impl Iterator<Item = Value> + '_ {
    salida.lines().filter_map(|l| serde_json::from_str(l).ok())
}

pub fn resultado_claude(salida: &str, exito: bool) -> (Resultado, Option<Value>) {
    let mut res = Resultado::default();
    let mut limites = None;
    for ev in eventos(salida) {
        match ev["type"].as_str() {
            Some("rate_limit_event") => {
                let v = &ev["rate_limit_info"]["unifiedWindows"];
                let (s, w) = (&v["five_hour"], &v["seven_day"]);
                res.reinicio = s["resetsAt"].as_f64().or(res.reinicio);
                let mut rl = json!({});
                for (clave, x) in [("five_hour", s), ("seven_day", w)] {
                    if let Some(u) = x["utilization"].as_f64() {
                        rl[clave] = json!({"used_percentage": (u * 1000.0).round() / 10.0, "resets_at": x["resetsAt"]});
                    }
                }
                limites = Some(rl);
            }
            Some("result") => {
                let u = &ev["usage"];
                res.ok = exito && !ev["is_error"].as_bool().unwrap_or(false);
                res.tokens = Some(
                    ["input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens", "output_tokens"]
                        .iter()
                        .filter_map(|k| u[*k].as_u64())
                        .sum(),
                );
                if !res.ok {
                    let texto = ev["result"].as_str().or(ev["subtype"].as_str()).unwrap_or("error");
                    res.error = Some(texto.chars().take(200).collect());
                }
            }
            _ => {}
        }
    }
    (res, limites)
}

pub fn resultado_codex(salida: &str, exito: bool) -> Resultado {
    let mut res = Resultado { ok: exito, ..Default::default() };
    for ev in eventos(salida) {
        match ev["type"].as_str() {
            Some("turn.completed") => {
                let u = &ev["usage"];
                res.tokens = Some(u["input_tokens"].as_u64().unwrap_or(0) + u["output_tokens"].as_u64().unwrap_or(0));
            }
            Some(tipo @ ("turn.failed" | "error")) => {
                res.ok = false;
                let texto = ev["error"]["message"].as_str().or(ev["message"].as_str()).unwrap_or(tipo);
                res.error = Some(texto.chars().take(200).collect());
            }
            _ => {}
        }
    }
    res
}

fn ejecutar(mut cmd: Command, limite: Duration) -> io::Result<Output> {
    let mut hijo = cmd.spawn()?;
    let lector = |flujo: Option<Box<dyn Read + Send>>| {
        thread::spawn(move || {
            let mut datos = Vec::new();
            if let Some(mut f) = flujo {
                let _ = f.read_to_end(&mut datos);
            }
            datos
        })
    };
    let salida = lector(hijo.stdout.take().map(|f| Box::new(f) as Box<dyn Read + Send>));
    let errores = lector(hijo.stderr.take().map(|f| Box::new(f) as Box<dyn Read + Send>));
    let inicio = Instant::now();
    let status = loop {
        if let Some(status) = hijo.try_wait()? {
            break status;
        }
        if inicio.elapsed() > limite {
            let _ = hijo.kill();
            let _ = hijo.wait();
            return Err(io::Error::new(io::ErrorKind::TimedOut, "tiempo agotado"));
        }
        thread::sleep(Duration::from_millis(200));
    };
    Ok(Output {
        status,
        stdout: salida.join().unwrap_or_default(),
        stderr: errores.join().unwrap_or_default(),
    })
}

pub fn ping(id: &str, cfg: &Config) -> Resultado {
    let Some(cuenta) = cuentas::buscar(id) else {
        return Resultado { error: Some("cuenta no encontrada".into()), ..Default::default() };
    };
    let Some(ruta) = binario(&cuenta.servicio, cfg) else {
        return Resultado { error: Some(format!("{} no encontrado", candidatos(&cuenta.servicio)[0])), ..Default::default() };
    };
    let _ = std::fs::create_dir_all(rutas::ping());
    let mut path = vec![ruta.parent().map(PathBuf::from).unwrap_or_default()];
    path.extend(carpetas());
    let mut cmd = Command::new(&ruta);
    entorno_cuenta(&mut cmd, &cuenta);
    cmd.current_dir(rutas::ping())
        .env("PATH", std::env::join_paths(path).unwrap_or_default())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if cuenta.servicio == "Claude" {
        cmd.env("MAX_THINKING_TOKENS", "0")
            .env("CLAUDE_CODE_DISABLE_CLAUDE_MDS", "1")
            .env("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC", "1")
            .args(["-p", "Di ok", "--model", "haiku", "--effort", "low", "--setting-sources", "project"])
            .args(["--system-prompt", "Responde solo: ok", "--tools", "", "--strict-mcp-config"])
            .args(["--disable-slash-commands", "--no-session-persistence", "--output-format", "stream-json", "--verbose"]);
    } else {
        let instrucciones = rutas::ping().join("instrucciones.md");
        let _ = std::fs::write(&instrucciones, "Responde solo: ok\n");
        cmd.args(["exec", "--ephemeral", "--skip-git-repo-check", "--ignore-user-config", "-s", "read-only"])
            .args(["-m", "gpt-6-luna", "-c", "model_reasoning_effort=low", "-c", "project_doc_max_bytes=0"])
            .arg("-c")
            .arg(format!("model_instructions_file={}", instrucciones.to_string_lossy().replace('\\', "/")))
            .args(["-c", "web_search=disabled"])
            .args(CODEX_SIN.iter().flat_map(|f| ["-c".to_string(), format!("features.{f}=false")]))
            .args(["--json", "Di ok"]);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let salida = match ejecutar(cmd, Duration::from_secs(180)) {
        Ok(s) => s,
        Err(e) => return Resultado { error: Some(e.to_string()), ..Default::default() },
    };
    let texto = String::from_utf8_lossy(&salida.stdout);
    let mut res = if cuenta.servicio == "Claude" {
        let (res, limites) = resultado_claude(&texto, salida.status.success());
        if let Some(rl) = limites {
            uso::recibir_para(&cuenta.id, &rl, None);
        }
        res
    } else {
        resultado_codex(&texto, salida.status.success())
    };
    if !res.ok && res.error.is_none() {
        let err = String::from_utf8_lossy(&salida.stderr);
        res.error = Some(err.trim().lines().last().unwrap_or("error").chars().take(200).collect());
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entorno_powershell_por_cuenta() {
        let cuenta = cuentas::Cuenta {
            id: "Claude-3".into(),
            servicio: "Claude".into(),
            dir: PathBuf::from("/tmp/o'brien/.claude-3"),
            activa: true,
            alias: None,
            barra: true,
            creada: true,
        };
        let linea = entorno_powershell(&cuenta, std::path::Path::new("/opt/bin/claude"));
        assert_eq!(linea, "$env:CLAUDE_CONFIG_DIR = '/tmp/o''brien/.claude-3'; $env:Path = '/opt/bin' + ';' + $env:Path");
        let guion = guion_terminal(&cuenta, std::path::Path::new("/opt/bin/claude"), "Claude · AN");
        assert!(guion.starts_with(&linea) && guion.ends_with("; & '/opt/bin/claude'"));
        let predeterminada = cuentas::Cuenta { dir: rutas::home().join(".codex"), servicio: "Codex".into(), ..cuenta.clone() };
        assert!(entorno_powershell(&predeterminada, std::path::Path::new("/opt/bin/codex")).starts_with("Remove-Item Env:CODEX_HOME"));
        let guion = guion_sh(&cuenta, std::path::Path::new("/opt/bin/claude"), "Claude · AN");
        assert!(guion.starts_with("export CLAUDE_CONFIG_DIR='/tmp/o'\\''brien/.claude-3'\nexport PATH='/opt/bin':\"$PATH\"\n"));
        assert!(guion.ends_with("\nexec '/opt/bin/claude'"));
        let otra = cuentas::Cuenta { dir: PathBuf::from("/datos/claude"), id: "Claude".into(), ..cuenta };
        assert!(entorno_powershell(&otra, std::path::Path::new("/opt/bin/claude")).starts_with("$env:CLAUDE_CONFIG_DIR = '/datos/claude'"));
    }
}
