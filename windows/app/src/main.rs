#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod icono;
mod recursos;

use luse_core::{avisos, closego, cuentas, errores, renovar, rutas, statusline, terminal, uso};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, LogicalSize, Manager, State, WebviewWindow, WindowEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_positioner::{Position, WindowExt};
use tauri_plugin_updater::UpdaterExt;

const ANCHO: f64 = 360.0;
const INICIO: &str = if cfg!(target_os = "macos") { "Abrir al iniciar sesión" } else { "Iniciar con Windows" };
const ENLACES: [(&str, &str); 5] = [
    ("github", "https://github.com/aleff-eco"),
    ("portafolio", "https://www.devaleff.com/"),
    ("repositorio", "https://github.com/aleff-eco/luseia"),
    ("reinicios", "https://chatgpt.com/codex/settings/usage"),
    ("reinicios-claude", "https://claude.ai/settings/usage"),
];

#[derive(Default)]
struct Compartido {
    aviso: Arc<(Mutex<bool>, Condvar)>,
    oculto_en: AtomicU64,
    bandeja_conocida: AtomicBool,
    closego: Mutex<Option<Arc<AtomicBool>>>,
    muestreo: Mutex<recursos::Muestreo>,
    bandejas: Mutex<Vec<String>>,
    version_nueva: Mutex<Option<String>>,
}

fn milis() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn bloquear<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn despertar(compartido: &Compartido) {
    let (bandera, cv) = &*compartido.aviso;
    *bloquear(bandera) = true;
    cv.notify_all();
}

fn preferencias_guardadas() -> Value {
    let mut p = rutas::leer(&rutas::preferencias()).unwrap_or(json!({}));
    if !p.is_object() {
        p = json!({});
    }
    p
}

fn buscar_version(app: &AppHandle) -> bool {
    let Ok(actualizador) = app.updater() else { return false };
    let Ok(resultado) = tauri::async_runtime::block_on(actualizador.check()) else { return false };
    let nueva = resultado.map(|actualizacion| actualizacion.version);
    let compartido = app.state::<Compartido>();
    let mut guardada = bloquear(&compartido.version_nueva);
    if *guardada != nueva {
        guardada.clone_from(&nueva);
        let _ = app.emit("version_nueva", nueva);
    }
    true
}

#[tauri::command]
async fn instalar_version(app: AppHandle) -> Result<(), String> {
    let actualizacion = app
        .updater()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| e.to_string())?
        .ok_or("LUSE ya está al día")?;
    if let Err(error) = actualizacion.download_and_install(|_, _| {}, || {}).await {
        errores::registrar("Actualizar LUSE", &error.to_string());
        return Err(error.to_string());
    }
    app.restart()
}

fn ventana(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window("main")
}

fn colocar(app: &AppHandle, w: &WebviewWindow) {
    let compartido = app.state::<Compartido>();
    let posicion = if compartido.bandeja_conocida.load(Ordering::Relaxed) {
        Position::TrayCenter
    } else if cfg!(target_os = "macos") {
        Position::TopRight
    } else {
        Position::BottomRight
    };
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

fn crear_bandeja(app: &AppHandle, id: &str, servicio: &str) -> tauri::Result<()> {
    let abrir = MenuItem::with_id(app, format!("abrir-{id}"), "Abrir LUSE", true, None::<&str>)?;
    let cerrar = MenuItem::with_id(app, format!("salir-{id}"), "Salir", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&abrir, &cerrar])?;
    TrayIconBuilder::with_id(id)
        .icon(icono::dibujar(servicio, None, None, None, false, icono::tema_claro(), false))
        .tooltip("LUSE")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, evento| {
            let id = evento.id().as_ref();
            if id.starts_with("abrir-") {
                mostrar(app);
            } else if id.starts_with("salir-") {
                salir(app.clone());
            }
        })
        .on_tray_icon_event(|bandeja, evento| {
            let app = bandeja.app_handle();
            tauri_plugin_positioner::on_tray_event(app, &evento);
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = evento {
                app.state::<Compartido>().bandeja_conocida.store(true, Ordering::Relaxed);
                alternar(app);
            }
        })
        .build(app)?;
    Ok(())
}

fn texto_bandeja(detalle: &cuentas::Detalle, d: Option<&uso::Datos>) -> String {
    let es = avisos::es_espanol();
    let titulo = if d.is_some_and(|datos| datos.multiple) { format!("{} · {}", detalle.servicio, detalle.iniciales) } else { detalle.servicio.clone() };
    let pct = |v: Option<f64>| v.map(|x| if es { format!("{} %", x.round()) } else { format!("{}%", x.round()) }).unwrap_or_else(|| "–".into());
    let hora = d.and_then(|datos| datos.reinicio).and_then(renovar::fecha).map(|t| t.format("%H:%M").to_string());
    let sesion = d.and_then(|datos| datos.sesion);
    let semana = d.and_then(|datos| datos.semana);
    let (sesion_txt, semana_txt, reinicia) = if es { ("Sesión", "Semana", "se reinicia a las") } else { ("Session", "Week", "resets at") };
    let mut texto = format!("{titulo}\n{sesion_txt} {}", pct(sesion));
    if let Some(hora) = hora {
        texto.push_str(&format!(" · {reinicia} {hora}"));
    }
    texto.push_str(&format!("\n{semana_txt} {}", pct(semana)));
    texto
}

fn actualizar_bandeja(app: &AppHandle, datos: &uso::DatosCuentas) -> bool {
    let preferencias = preferencias_guardadas();
    let libre = preferencias["libre"].as_bool().unwrap_or(false);
    let circulo = preferencias["circulo"].as_bool().unwrap_or(false);
    let claro = icono::tema_claro();
    let detalles_ordenados = cuentas::detalles();
    let mut visibles: Vec<String> = detalles_ordenados
        .iter()
        .filter(|(_, detalle)| detalle.activa && detalle.barra)
        .map(|(id, _)| id.clone())
        .collect();
    let detalles: BTreeMap<_, _> = detalles_ordenados.into_iter().collect();
    if visibles.iter().all(|id| !datos.contains_key(id)) {
        visibles.push("luse".into());
    }
    let compartido = app.state::<Compartido>();
    let mut bandejas = bloquear(&compartido.bandejas);
    if *bandejas != visibles {
        for id in bandejas.iter() {
            let _ = app.remove_tray_by_id(id);
        }
        let mut creadas = Vec::new();
        for id in &visibles {
            let servicio = detalles.get(id).map(|detalle| detalle.servicio.as_str()).unwrap_or("LUSE");
            if crear_bandeja(app, id, servicio).is_ok() {
                creadas.push(id.clone());
            }
        }
        *bandejas = creadas;
    }
    let mut ok = true;
    for id in &visibles {
        let Some(t) = app.tray_by_id(id) else {
            ok = false;
            continue;
        };
        if id == "luse" {
            ok &= t.set_icon(Some(icono::dibujar("LUSE", None, None, None, false, claro, circulo))).is_ok();
            let _ = t.set_tooltip(Some("LUSE"));
            let _ = t.set_visible(true);
            continue;
        }
        let Some(detalle) = detalles.get(id) else { continue };
        let d = datos.get(id);
        let valor = d.and_then(|d| d.sesion).map(|v| if libre { 100.0 - v } else { v });
        let multiple = d.is_some_and(|datos| datos.multiple)
            || detalles.values().filter(|otra| otra.activa && otra.servicio == detalle.servicio).count() > 1;
        ok &= t
            .set_icon(Some(icono::dibujar(
                &detalle.servicio,
                valor,
                d.and_then(|d| d.sesion),
                Some(&detalle.iniciales),
                multiple,
                claro,
                circulo,
            )))
            .is_ok();
        let _ = t.set_tooltip(Some(texto_bandeja(detalle, d)));
        let _ = t.set_visible(true);
    }
    if !ok {
        for id in std::mem::take(&mut *bandejas) {
            let _ = app.remove_tray_by_id(&id);
        }
    }
    ok
}

fn ciclo(app: AppHandle) {
    let aviso = app.state::<Compartido>().aviso.clone();
    loop {
        let datos = uso::consultar(true, false);
        // Fix bandeja al iniciar Windows
        let mut intentos = 0;
        while !actualizar_bandeja(&app, &datos) {
            intentos += 1;
            if intentos == 24 {
                errores::registrar("bandeja", "Windows no aceptó el icono de la bandeja tras 2 min de reintentos");
                break;
            }
            std::thread::sleep(Duration::from_secs(5));
        }
        let _ = app.emit("datos", &datos);
        let proximo = renovar::tick();
        let _ = app.emit("renovar", renovar::estado_json());
        let proximo = [proximo, avisos::proximo_reinicio()].into_iter().flatten().reduce(f64::min);
        let espera = proximo.map(|p| p - rutas::ahora()).unwrap_or(180.0).clamp(1.0, 180.0);
        let (bandera, cv) = &*aviso;
        let guardia = bloquear(bandera);
        let (mut guardia, _) = cv.wait_timeout_while(guardia, Duration::from_secs_f64(espera), |avisado| !*avisado).unwrap_or_else(PoisonError::into_inner);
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
        let otro_activo = bloquear(&app.state::<Compartido>().closego)
            .as_ref()
            .is_some_and(|actual| !Arc::ptr_eq(actual, &activo) && actual.load(Ordering::Relaxed));
        if !otro_activo {
            closego::mantener_despierto(false);
        }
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
    recursos::medir(&mut bloquear(&compartido.muestreo))
}

#[tauri::command]
fn logo(servicio: String) -> &'static str {
    icono::logo(&servicio)
}

#[tauri::command]
fn close_go_estado(compartido: State<Compartido>) -> bool {
    bloquear(&compartido.closego).as_ref().is_some_and(|a| a.load(Ordering::Relaxed))
}

#[tauri::command]
async fn close_go(app: AppHandle, activar: bool) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let compartido = app.state::<Compartido>();
        let mut actual = bloquear(&compartido.closego);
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
        if !closego::disponible() {
            return Err("sin-tapa".into());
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
        if let Some(bandera) = bloquear(&compartido.closego).take() {
            bandera.store(false, Ordering::Relaxed);
        }
        let estado = renovar::restablecer();
        let _ = rutas::guardar(&rutas::preferencias(), &json!({"libre": false, "circulo": false}));
        if let Err(error) = app.autolaunch().enable() {
            errores::registrar(INICIO, &error.to_string());
        }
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

async fn en_segundo_plano(tarea: impl FnOnce() -> Value + Send + 'static) -> Value {
    tauri::async_runtime::spawn_blocking(tarea).await.unwrap_or(Value::Null)
}

fn refrescar(app: &AppHandle, con_renovar: bool) {
    let datos = uso::consultar(false, false);
    actualizar_bandeja(app, &datos);
    let _ = app.emit("datos", &datos);
    if con_renovar {
        let _ = app.emit("renovar", renovar::estado_json());
    }
    despertar(&app.state::<Compartido>());
}

#[tauri::command]
async fn cuentas() -> Value {
    en_segundo_plano(cuentas::json).await
}

#[tauri::command]
async fn activar_cuentas(app: AppHandle, cambios: Value) -> Value {
    en_segundo_plano(move || {
        let resultado = cuentas::activar(&cambios);
        refrescar(&app, true);
        resultado
    })
    .await
}

#[tauri::command]
async fn editar_cuentas(app: AppHandle, cambios: Value) -> Value {
    en_segundo_plano(move || {
        let resultado = cuentas::editar(&cambios);
        refrescar(&app, false);
        resultado
    })
    .await
}

#[tauri::command]
async fn ordenar_cuentas(app: AppHandle, ids: Vec<String>) -> Value {
    en_segundo_plano(move || {
        let resultado = cuentas::ordenar(&ids);
        refrescar(&app, true);
        resultado
    })
    .await
}

#[tauri::command]
async fn agregar_cuenta(app: AppHandle, servicio: String) -> Value {
    en_segundo_plano(move || {
        let mut resultado = cuentas::agregar(&servicio);
        if resultado.ok {
            if let Some(id) = resultado.id.as_deref() {
                if let Err(error) = luse_core::ping::iniciar_sesion(id, &renovar::config()) {
                    resultado.ok = false;
                    resultado.mensaje = Some(error);
                }
            }
        }
        actualizar_bandeja(&app, &uso::consultar(false, false));
        despertar(&app.state::<Compartido>());
        json!(resultado)
    })
    .await
}

#[tauri::command]
async fn eliminar_cuenta(app: AppHandle, id: String) -> Value {
    en_segundo_plano(move || {
        let resultado = cuentas::eliminar(&id);
        refrescar(&app, true);
        resultado
    })
    .await
}

#[tauri::command]
async fn usar_cuenta(app: AppHandle, id: String) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let resultado = cuentas::usar(&id)?;
        refrescar(&app, true);
        Ok(resultado)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn iniciar_sesion(id: String) -> Result<(), String> {
    luse_core::ping::iniciar_sesion(&id, &renovar::config())
}

#[tauri::command]
fn abrir_terminal(id: String) -> Result<(), String> {
    luse_core::ping::abrir_terminal(&id, &renovar::config())
}

fn abrir_url(url: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .creation_flags(0x0800_0000)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "macos")]
    std::process::Command::new("/usr/bin/open").arg(url).spawn().map_err(|e| e.to_string())?;
    #[cfg(not(any(windows, target_os = "macos")))]
    let _ = url;
    Ok(())
}

#[tauri::command]
fn instalar(servicio: String) -> Result<(), String> {
    let (_, url) = luse_core::ping::INSTALAR.iter().find(|(n, _)| *n == servicio).ok_or("servicio")?;
    abrir_url(url)
}

#[tauri::command]
fn abrir(destino: String) -> Result<(), String> {
    let (_, url) = ENLACES.iter().find(|(n, _)| *n == destino).ok_or("destino")?;
    abrir_url(url)
}

#[tauri::command]
fn info(app: AppHandle) -> Value {
    let carpeta = rutas::exe().and_then(|exe| exe.parent().map(std::path::Path::to_path_buf));
    json!({
        "version": app.package_info().version.to_string(),
        "nueva": bloquear(&app.state::<Compartido>().version_nueva).clone(),
        "closeGo": closego::disponible(),
        "terminal": carpeta.is_some_and(|dir| terminal::instalada(&dir)),
    })
}

#[tauri::command]
fn preferencias(app: AppHandle) -> Value {
    let mut p = preferencias_guardadas();
    p["inicio"] = json!(app.autolaunch().is_enabled().unwrap_or(false));
    p
}

#[tauri::command]
async fn guardar_preferencias(app: AppHandle, cambios: Value) -> Value {
    en_segundo_plano(move || {
        let mut p = preferencias_guardadas();
        for clave in ["libre", "circulo", "cpu", "ram", "gpu"] {
            if let Some(valor) = cambios[clave].as_bool() {
                p[clave] = json!(valor);
            }
        }
        if let Some(inicio) = cambios["inicio"].as_bool() {
            let resultado = if inicio { app.autolaunch().enable() } else { app.autolaunch().disable() };
            if let Err(error) = resultado {
                errores::registrar(INICIO, &error.to_string());
            }
        }
        let _ = rutas::guardar(&rutas::preferencias(), &p);
        actualizar_bandeja(&app, &uso::consultar(false, false));
        preferencias(app)
    })
    .await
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
fn errores_lista() -> Vec<Value> {
    errores::lista()
}

#[tauri::command]
fn registrar_error(origen: String, mensaje: String) {
    errores::registrar(&origen, &mensaje);
}

#[tauri::command]
fn borrar_errores() {
    errores::borrar();
}

#[tauri::command]
fn salir(app: AppHandle) {
    closego::desactivar();
    app.exit(0);
}

fn main() {
    errores::capturar_panicos("app");
    let args: Vec<String> = std::env::args().collect();
    if let Some(codigo) = luse_core::cli::ejecutar(&args) {
        std::process::exit(codigo);
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| mostrar(app)))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, None))
        .plugin(tauri_plugin_positioner::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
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
            activar_cuentas,
            editar_cuentas,
            ordenar_cuentas,
            agregar_cuenta,
            eliminar_cuenta,
            usar_cuenta,
            iniciar_sesion,
            abrir_terminal,
            instalar,
            abrir,
            info,
            ajustar_alto,
            errores_lista,
            registrar_error,
            borrar_errores,
            instalar_version,
            salir
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let handle = app.handle().clone();
            closego::desactivar();
            if !rutas::preferencias().exists() {
                if let Err(error) = handle.autolaunch().enable() {
                    errores::registrar(INICIO, &error.to_string());
                }
                if let Some(exe) = statusline::ejecutable() {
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

            actualizar_bandeja(&handle, &uso::consultar(false, false));
            let buscador = handle.clone();
            std::thread::spawn(move || loop {
                let espera = if buscar_version(&buscador) { 6 * 3600 } else { 600 };
                std::thread::sleep(Duration::from_secs(espera));
            });
            std::thread::spawn(move || ciclo(handle));
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("no se pudo iniciar LUSE");
}
