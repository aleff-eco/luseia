use chrono::{NaiveDate, NaiveDateTime};
use luse_core::ping::{resultado_claude, resultado_codex, Resultado};
use luse_core::renovar::{anotar, siguiente, validar, vista, Config, Estado, VENTANA};
use serde_json::{json, Value};

fn casos() -> Value {
    let ruta = concat!(env!("CARGO_MANIFEST_DIR"), "/../../pruebas/casos-renovar.json");
    serde_json::from_str(&std::fs::read_to_string(ruta).unwrap()).unwrap()
}

fn f(v: &Value) -> Option<NaiveDateTime> {
    v.as_str().map(|s| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S").unwrap())
}

fn config(casos: &Value, nombre: &str) -> Config {
    serde_json::from_value(casos["configs"][nombre].clone()).unwrap()
}

#[test]
fn siguiente_coincide_con_python() {
    let c = casos();
    for caso in c["siguiente"].as_array().unwrap() {
        let cfg = config(&c, caso["config"].as_str().unwrap());
        let t = siguiente(f(&caso["ahora"]).unwrap(), &cfg, f(&caso["reinicio"]), f(&caso["semana_hasta"]), f(&caso["reintentar"]));
        assert_eq!(t, f(&caso["espera"]), "{}", caso["nombre"]);
    }
}

#[test]
fn vista_coincide_con_python() {
    let c = casos();
    for caso in c["vista"].as_array().unwrap() {
        let cfg = config(&c, caso["config"].as_str().unwrap());
        let dia = NaiveDate::parse_from_str(caso["dia"].as_str().unwrap(), "%Y-%m-%d").unwrap();
        let v: Vec<Value> = vista(&cfg, dia)
            .into_iter()
            .map(|(a, b)| json!([a.format("%H:%M").to_string(), b.format("%H:%M").to_string()]))
            .collect();
        assert_eq!(Value::Array(v), caso["ventanas"]);
    }
}

#[test]
fn validar_rechaza_y_acepta() {
    let mut base = Config::default();
    base.cuentas.insert("Codex".into(), false);
    let malo = validar(&json!({"desde": 20, "hasta": 8, "dias": [9], "activo": "si", "cuentas": {"Otro": true}}), &base);
    assert_eq!((malo.desde, malo.hasta, &malo.dias, malo.activo), (base.desde, base.hasta, &base.dias, base.activo));
    assert!(!malo.cuentas.contains_key("Otro"));
    let bueno = validar(&json!({"desde": 7, "hasta": 18, "dias": [4, 0, 0], "activo": true, "cuentas": {"Codex": true}}), &base);
    assert_eq!((bueno.desde, bueno.hasta, bueno.dias, bueno.activo, bueno.cuentas["Codex"]), (7, 18, vec![0, 4], true, true));
}

#[test]
fn lee_resultados() {
    let claude = [
        json!({"type": "rate_limit_event", "rate_limit_info": {"unifiedWindows": {
            "five_hour": {"utilization": 0, "resetsAt": 1796432400},
            "seven_day": {"utilization": 0.07, "resetsAt": 1797008400}}}}),
        json!({"type": "result", "is_error": false, "result": "ok",
            "usage": {"input_tokens": 2, "cache_read_input_tokens": 707, "output_tokens": 4}}),
    ]
    .map(|v| v.to_string())
    .join("\n");
    let (res, limites) = resultado_claude(&claude, true);
    assert_eq!(res, Resultado { ok: true, reinicio: Some(1796432400.0), tokens: Some(713), error: None });
    assert_eq!(limites.unwrap()["seven_day"], json!({"used_percentage": 7.0, "resets_at": 1797008400}));

    let (error, _) = resultado_claude(&json!({"type": "result", "is_error": true, "result": "limite"}).to_string(), false);
    assert_eq!(error, Resultado { ok: false, reinicio: None, tokens: Some(0), error: Some("limite".into()) });

    let codex = json!({"type": "turn.completed", "usage": {"input_tokens": 900, "cached_input_tokens": 800, "output_tokens": 5}});
    assert_eq!(resultado_codex(&codex.to_string(), true).tokens, Some(905));
}

#[test]
fn anota_exitos_y_fallos() {
    let mut estado = Estado::default();
    let fallo = Resultado { error: Some("x".into()), ..Default::default() };
    anotar(&mut estado, "Claude", &fallo, 1000.0);
    anotar(&mut estado, "Claude", &fallo, 1100.0);
    assert_eq!(estado.cuentas["Claude"].reintentar, Some(1220.0));
    anotar(&mut estado, "Claude", &Resultado { ok: true, reinicio: Some(5000.0), ..Default::default() }, 1200.0);
    assert_eq!((estado.cuentas["Claude"].ventana_hasta, estado.cuentas["Claude"].fallos), (Some(5000.0), 0));
    anotar(&mut estado, "Codex", &Resultado { ok: true, ..Default::default() }, 1300.0);
    assert_eq!(estado.cuentas["Codex"].ventana_hasta, Some(1300.0 + VENTANA as f64));
    assert_eq!(estado.historial.len(), 4);
}
