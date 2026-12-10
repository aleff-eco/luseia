use crate::rutas;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const MAXIMO: usize = 100;
const LARGO: usize = 2000;

pub fn ruta() -> PathBuf {
    rutas::cache().join("errores.json")
}

fn leer_de(ruta: &Path) -> Vec<Value> {
    rutas::leer(ruta).and_then(|v| v.as_array().cloned()).unwrap_or_default()
}

fn agregar(lista: &mut Vec<Value>, origen: &str, mensaje: &str, ts: f64) {
    let mensaje: String = mensaje.trim().chars().take(LARGO).collect();
    if let Some(ultimo) = lista.last_mut().filter(|u| u["origen"] == origen && u["mensaje"] == mensaje.as_str()) {
        ultimo["veces"] = json!(ultimo["veces"].as_u64().unwrap_or(1) + 1);
        ultimo["ts"] = json!(ts);
    } else {
        lista.push(json!({"ts": ts, "origen": origen, "mensaje": mensaje, "version": env!("CARGO_PKG_VERSION")}));
    }
    let sobra = lista.len().saturating_sub(MAXIMO);
    lista.drain(..sobra);
}

pub fn registrar(origen: &str, mensaje: &str) {
    if mensaje.trim().is_empty() {
        return;
    }
    let _candado = rutas::candado("errores.lock");
    let ruta = ruta();
    let mut lista = leer_de(&ruta);
    agregar(&mut lista, origen, mensaje, rutas::ahora());
    let _ = rutas::guardar(&ruta, &lista);
}

pub fn lista() -> Vec<Value> {
    leer_de(&ruta())
}

pub fn borrar() {
    let _candado = rutas::candado("errores.lock");
    let _ = std::fs::remove_file(ruta());
}

pub fn capturar_panicos(origen: &'static str) {
    let previo = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let texto = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "panic".into());
        let lugar = info.location().map(|l| format!(" ({}:{})", l.file(), l.line())).unwrap_or_default();
        registrar(origen, &format!("{texto}{lugar}"));
        previo(info);
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agrupa_repetidos_y_limita() {
        let mut lista = Vec::new();
        agregar(&mut lista, "app", "fallo", 1.0);
        agregar(&mut lista, "app", " fallo ", 2.0);
        assert_eq!(lista.len(), 1);
        assert_eq!(lista[0]["veces"], 2);
        assert_eq!(lista[0]["ts"], 2.0);
        for i in 0..MAXIMO + 5 {
            agregar(&mut lista, "app", &format!("otro {i}"), 3.0);
        }
        assert_eq!(lista.len(), MAXIMO);
        assert_eq!(lista.last().unwrap()["mensaje"], format!("otro {}", MAXIMO + 4));
    }
}
