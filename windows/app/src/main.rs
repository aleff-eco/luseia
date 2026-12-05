#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod icono;
mod recursos;

use luse_core::{avisos, closego, renovar, rutas, statusline, uso};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, LogicalSize, Manager, State, WebviewWindow, WindowEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_positioner::{Position, WindowExt};

const ANCHO: f64 = 360.0;
const BANDEJAS: [&str; 3] = ["Claude", "Codex", "LUSE"];

#[derive(Default)]
struct Compartido {
    aviso: Arc<(Mutex<bool>, Condvar)>,
    oculto_en: AtomicU64,
    bandeja_conocida: AtomicBool,
    closego: Mutex<Option<Arc<AtomicBool>>>,
    muestreo: Mutex<recursos::Muestreo>,
}

fn milis() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn despertar(compartido: &Compartido) {
    let (bandera, cv) = &*compartido.aviso;
    *bandera.lock().unwrap() = true;
    cv.notify_all();
}

fn preferencias_guardadas() -> Value {
    let mut p = rutas::leer(&rutas::preferencias()).unwrap_or(json!({}));
    if !p.is_object() {
        p = json!({});
    }
    p
}

fn ventana(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window("main")
}

fn colocar(app: &AppHandle, w: &WebviewWindow) {
    let compartido = app.state::<Compartido>();
    let posicion = if compartido.bandeja_conocida.load(Ordering::Relaxed) { Position::TrayCenter } else { Position::BottomRight };
    let _ = w.move_window(posicion);
}

fn mostrar(app: &AppHandle) {
    if let Some(w) = ventana(app) {
        colocar(app, &w);
        let _ = w.show();
        let _ = w.set_focus();
        let _ = w.emit("mostrar", ());
    }
}

fn alternar(app: &AppHandle) {
    let Some(w) = ventana(app) else { return };
    if w.is_visible().unwrap_or(false) {
        let _ = w.hide();
    } else if milis().saturating_sub(app.state::<Compartido>().oculto_en.load(Ordering::Relaxed)) > 300 {
        mostrar(app);
    }
}

fn texto_bandeja(nombre: &str, d: &uso::Datos) -> String {
    let pct = |v: Option<f64>| v.map(|x| format!("{}%", x.round())).unwrap_or_else(|| "–".into());
    format!("{nombre}: sesión {} · semana {}", pct(d.sesion), pct(d.semana))
}

fn actualizar_bandeja(app: &AppHandle, datos: &BTreeMap<String, uso::Datos>) {
    let preferencias = preferencias_guardadas();
    let libre = preferencias["libre"].as_bool().unwrap_or(false);
    let circulo = preferencias["circulo"].as_bool().unwrap_or(false);
    let claro = icono::tema_claro();
    for nombre in ["Claude", "Codex"] {
        let Some(t) = app.tray_by_id(nombre) else { continue };
        match datos.get(nombre) {
            Some(d) => {
                let valor = d.sesion.map(|v| if libre { 100.0 - v } else { v });
                let _ = t.set_icon(Some(icono::dibujar(nombre, valor, d.sesion, claro, circulo)));
                let _ = t.set_tooltip(Some(texto_bandeja(nombre, d)));
                let _ = t.set_visible(true);
            }
            None => {
                let _ = t.set_visible(false);
            }
        }
    }
    if let Some(t) = app.tray_by_id("LUSE") {
        let _ = t.set_icon(Some(icono::dibujar("LUSE", None, None, claro, circulo)));
        let _ = t.set_visible(datos.is_empty());
    }
}

fn ciclo(app: AppHandle) {
    let aviso = app.state::<Compartido>().aviso.clone();
    loop {
        let datos = uso::consultar(true, false);
        actualizar_bandeja(&app, &datos);
        let _ = app.emit("datos", &datos);
        let proximo = renovar::tick();
        let _ = app.emit("renovar", renovar::estado_json());
        let proximo = [proximo, avisos::proximo_reinicio()].into_iter().flatten().reduce(f64::min);
        let espera = proximo.map(|p| p - rutas::ahora()).unwrap_or(180.0).clamp(1.0, 180.0);
        let (bandera, cv) = &*aviso;
        let guardia = bandera.lock().unwrap();
        let (mut guardia, _) = cv.wait_timeout_while(guardia, Duration::from_secs_f64(espera), |avisado| !*avisado).unwrap();
        *guardia = false;
    }
}

fn mantener_close_go(app: AppHandle, activo: Arc<AtomicBool>) {
    std::thread::spawn(move || {
        closego::mantener_despierto(true);
        while activo.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_secs(5));
            if matches!(closego::bateria(), Some((nivel, false)) if nivel <= 10) {
                closego::desactivar();
                activo.store(false, Ordering::Relaxed);
                let _ = app.emit("close_go", false);
            }
        }
        closego::mantener_despierto(false);
    });
}

#[tauri::command]
async fn datos() -> Value {
    tauri::async_runtime::spawn_blocking(|| json!(uso::consultar(false, false))).await.unwrap_or(Value::Null)
}

#[tauri::command]
async fn actualizar(app: AppHandle, forzar: bool) -> Value {
    tauri::async_runtime::spawn_blocking(move || {
        let d = uso::consultar(true, forzar);
        actualizar_bandeja(&app, &d);
        json!(d)
    })
    .await
    .unwrap_or(Value::Null)
}

#[tauri::command]
async fn renovar_estado() -> Value {
    tauri::async_runtime::spawn_blocking(renovar::estado_json).await.unwrap_or(Value::Null)
}

#[tauri::command]
async fn renovar_config(app: AppHandle, cambios: Value) -> Value {
    tauri::async_runtime::spawn_blocking(move || {
        let estado = renovar::cambiar(&cambios);
        despertar(&app.state::<Compartido>());
        estado
    })
    .await
    .unwrap_or(Value::Null)
}

#[tauri::command]
fn recursos(compartido: State<Compartido>) -> Value {
    recursos::medir(&mut compartido.muestreo.lock().unwrap())
}

#[tauri::command]
fn logo(servicio: String) -> &'static str {
    icono::logo(&servicio)
}

#[tauri::command]
fn close_go_estado(compartido: State<Compartido>) -> bool {
    compartido.closego.lock().unwrap().as_ref().is_some_and(|a| a.load(Ordering::Relaxed))
}

#[tauri::command]
async fn close_go(app: AppHandle, activar: bool) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let compartido = app.state::<Compartido>();
        let mut actual = compartido.closego.lock().unwrap();
        let estaba_activo = actual.as_ref().is_some_and(|a| a.load(Ordering::Relaxed));
        if let Some(bandera) = actual.take() {
            bandera.store(false, Ordering::Relaxed);
        }
        if !activar {
            closego::desactivar();
            if estaba_activo {
                avisos::estado_close_go(false);
            }
            return Ok(false);
        }
        closego::activar()?;
        let bandera = Arc::new(AtomicBool::new(true));
        mantener_close_go(app.clone(), bandera.clone());
        *actual = Some(bandera);
        if !estaba_activo {
            avisos::estado_close_go(true);
        }
        Ok(true)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn restablecer(app: AppHandle) -> Value {
    tauri::async_runtime::spawn_blocking(move || {
        let compartido = app.state::<Compartido>();
        if let Some(bandera) = compartido.closego.lock().unwrap().take() {
            bandera.store(false, Ordering::Relaxed);
        }
        let estado = renovar::restablecer();
        let _ = rutas::guardar(&rutas::preferencias(), &json!({"libre": false, "circulo": false}));
        actualizar_bandeja(&app, &uso::consultar(false, false));
        despertar(&compartido);
        estado
    })
    .await
    .unwrap_or(Value::Null)
}

#[tauri::command]
fn avisos_estado() -> Value {
    avisos::estado_json()
}

#[tauri::command]
async fn avisos_config(app: AppHandle, cambios: Value) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cambio = avisos::configurar(&cambios)?;
        if cambio.probar {
            avisos::probar_async();
        }
        despertar(&app.state::<Compartido>());
        Ok(cambio.estado)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn avisos_probar() -> Value {
    avisos::probar_async();
    avisos::estado_json()
}

#[tauri::command]
fn cuentas() -> Value {
    let cfg = renovar::config();
    json!(renovar::SERVICIOS
        .iter()
        .map(|n| (n.to_string(), json!({
            "sesion": uso::sesion_iniciada(n),
            "cli": luse_core::ping::binario(n, &cfg).is_some(),
            "activa": uso::activa(n),
        })))
        .collect::<serde_json::Map<String, Value>>())
}

#[tauri::command]
fn servicios(app: AppHandle, cambios: Value) -> Value {
    let mut guardados: serde_json::Map<String, Value> = renovar::SERVICIOS
        .iter()
        .map(|nombre| (nombre.to_string(), json!(uso::activa(nombre))))
        .collect();
    for nombre in renovar::SERVICIOS {
        if let Some(valor) = cambios.get(nombre).and_then(Value::as_bool) {
            guardados.insert(nombre.to_string(), json!(valor));
        }
    }
    if guardados.values().filter_map(Value::as_bool).any(|activa| activa) {
        let _ = rutas::guardar(&rutas::servicios(), &guardados);
    }
    let datos = uso::consultar(false, false);
    actualizar_bandeja(&app, &datos);
    let _ = app.emit("datos", &datos);
    let _ = app.emit("renovar", renovar::estado_json());
    despertar(&app.state::<Compartido>());
    cuentas()
}

#[tauri::command]
fn iniciar_sesion(servicio: String) -> Result<(), String> {
    if !renovar::SERVICIOS.contains(&servicio.as_str()) {
        return Err("servicio".into());
    }
    luse_core::ping::iniciar_sesion(&servicio, &renovar::config())
}

#[tauri::command]
fn instalar(servicio: String) -> Result<(), String> {
    let (_, url) = luse_core::ping::INSTALAR.iter().find(|(n, _)| *n == servicio).ok_or("servicio")?;
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .creation_flags(0x0800_0000)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(windows))]
    let _ = url;
    Ok(())
}

#[tauri::command]
fn preferencias(app: AppHandle) -> Value {
    let mut p = preferencias_guardadas();
    p["inicio"] = json!(app.autolaunch().is_enabled().unwrap_or(false));
    p
}

#[tauri::command]
fn guardar_preferencias(app: AppHandle, cambios: Value) -> Value {
    let mut p = preferencias_guardadas();
    for clave in ["libre", "circulo", "cpu", "ram", "gpu"] {
        if let Some(valor) = cambios[clave].as_bool() {
            p[clave] = json!(valor);
        }
    }
    if let Some(inicio) = cambios["inicio"].as_bool() {
        let _ = if inicio { app.autolaunch().enable() } else { app.autolaunch().disable() };
    }
    let _ = rutas::guardar(&rutas::preferencias(), &p);
    actualizar_bandeja(&app, &uso::consultar(false, false));
    preferencias(app)
}

#[tauri::command]
fn ajustar_alto(app: AppHandle, alto: f64) {
    if let Some(w) = ventana(&app) {
        let _ = w.set_size(LogicalSize::new(ANCHO, alto.clamp(200.0, 900.0)));
        if w.is_visible().unwrap_or(false) {
            colocar(&app, &w);
        }
    }
}

#[tauri::command]
fn salir(app: AppHandle) {
    closego::desactivar();
    app.exit(0);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(codigo) = luse_core::cli::ejecutar(&args) {
        std::process::exit(codigo);
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| mostrar(app)))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, None))
        .plugin(tauri_plugin_positioner::init())
        .manage(Compartido::default())
        .invoke_handler(tauri::generate_handler![
            datos,
            actualizar,
            renovar_estado,
            renovar_config,
            recursos,
            logo,
            close_go,
            close_go_estado,
            preferencias,
            guardar_preferencias,
            restablecer,
            avisos_estado,
            avisos_config,
            avisos_probar,
            cuentas,
            servicios,
            iniciar_sesion,
            instalar,
            ajustar_alto,
            salir
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            closego::desactivar();
            if !rutas::preferencias().exists() {
                let _ = handle.autolaunch().enable();
                if let Ok(exe) = std::env::current_exe() {
                    let _ = statusline::instalar(&exe);
                }
                let _ = rutas::guardar(&rutas::preferencias(), &json!({"libre": false, "circulo": false}));
            }

            if let Some(w) = ventana(&handle) {
                let h = handle.clone();
                let w2 = w.clone();
                w.on_window_event(move |evento| {
                    if let WindowEvent::Focused(false) = evento {
                        let _ = w2.hide();
                        h.state::<Compartido>().oculto_en.store(milis(), Ordering::Relaxed);
                    }
                });
            }

            let abrir = MenuItem::with_id(app, "abrir", "Abrir LUSE", true, None::<&str>)?;
            let cerrar = MenuItem::with_id(app, "salir", "Salir", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&abrir, &cerrar])?;
            app.on_menu_event(|app, evento| match evento.id().as_ref() {
                "abrir" => mostrar(app),
                "salir" => salir(app.clone()),
                _ => {}
            });
            let claro = icono::tema_claro();
            let circulo = preferencias_guardadas()["circulo"].as_bool().unwrap_or(false);
            for nombre in BANDEJAS {
                TrayIconBuilder::with_id(nombre)
                    .icon(icono::dibujar(nombre, None, None, claro, circulo))
                    .tooltip("LUSE")
                    .menu(&menu)
                    .show_menu_on_left_click(false)
                    .on_tray_icon_event(|bandeja, evento| {
                        let app = bandeja.app_handle();
                        tauri_plugin_positioner::on_tray_event(app, &evento);
                        if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = evento {
                            app.state::<Compartido>().bandeja_conocida.store(true, Ordering::Relaxed);
                            alternar(app);
                        }
                    })
                    .build(app)?;
            }
            actualizar_bandeja(&handle, &uso::consultar(false, false));
            std::thread::spawn(move || ciclo(handle));
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("no se pudo iniciar LUSE");
}
