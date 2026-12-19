use crate::{avisos, closego, renovar, statusline, tarea, terminal, uso};
use serde_json::{json, Value};

pub fn ejecutar(args: &[String]) -> Option<i32> {
    let tiene = |f: &str| args.iter().any(|a| a == f);
    if let Some(i) = args.iter().position(|a| a == "--login") {
        let Some(id) = args.get(i + 1) else { return Some(1) };
        return Some(crate::ping::login(id, &renovar::config()).unwrap_or_else(|error| {
            eprintln!("{error}");
            1
        }));
    }
    if tiene("--statusline") {
        return Some(statusline::ejecutar(args));
    }
    if tiene("--renovar") {
        renovar::tick();
        return Some(0);
    }
    if tiene("--renovar-estado") {
        println!("{}", renovar::estado_json());
        return Some(0);
    }
    if tiene("--avisos-estado") {
        println!("{}", avisos::estado_json());
        return Some(0);
    }
    if let Some(i) = args.iter().position(|a| a == "--avisos-config") {
        let Some(cambios) = args.get(i + 1).and_then(|t| serde_json::from_str::<Value>(t).ok()) else {
            println!("{}", json!({"error": "configuración inválida"}));
            return Some(1);
        };
        match avisos::configurar(&cambios) {
            Ok(cambio) => {
                if cambio.probar {
                    let _ = avisos::probar();
                }
                println!("{}", cambio.estado);
                return Some(0);
            }
            Err(error) => {
                println!("{}", json!({"error": error}));
                return Some(1);
            }
        }
    }
    if tiene("--avisos-probar") {
        println!("{}", json!({"enviado": avisos::probar()}));
        return Some(0);
    }
    if let Some(i) = args.iter().position(|a| a == "--renovar-config") {
        let cambios: Value = args.get(i + 1).and_then(|t| serde_json::from_str(t).ok()).unwrap_or(json!({}));
        println!("{}", renovar::cambiar(&cambios));
        return Some(0);
    }
    if tiene("--restablecer") {
        println!("{}", renovar::restablecer());
        return Some(0);
    }
    if tiene("--json") {
        let datos = uso::consultar(true, tiene("--forzar") || tiene("--force"));
        println!("{}", serde_json::to_string(&datos).unwrap_or_default());
        return Some(0);
    }
    let carpeta = std::env::current_exe().ok().and_then(|exe| exe.parent().map(std::path::Path::to_path_buf));
    if tiene("--instalar-cli") {
        tarea::limpiar();
        if let Some(exe) = statusline::ejecutable() {
            let _ = statusline::actualizar(&exe);
        }
        return Some(if carpeta.is_some_and(|dir| terminal::instalar(&dir)) { 0 } else { 1 });
    }
    if tiene("--desinstalar") {
        closego::desactivar();
        tarea::limpiar();
        let _ = statusline::desinstalar();
        if let Some(dir) = carpeta {
            terminal::desinstalar(&dir);
        }
        return Some(0);
    }
    None
}
