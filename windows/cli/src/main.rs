use chrono::{Datelike, Local, TimeZone};
use luse_core::{avisos, cuentas, ping, renovar, uso};
use serde_json::{json, Map, Value};
use std::process::ExitCode;

const DIAS: [char; 7] = ['L', 'M', 'X', 'J', 'V', 'S', 'D'];
const EVENTOS: [&str; 6] = ["estado", "fresh", "fallo", "uso", "listo", "sesion"];

fn tx(es: &str, en: &str) -> String {
    if avisos::es_espanol() { es.into() } else { en.into() }
}

fn hora(ts: f64) -> String {
    Local.timestamp_opt(ts as i64, 0).single().map(|t| t.format("%H:%M").to_string()).unwrap_or_else(|| "?".into())
}

fn cuando(ts: f64) -> String {
    let Some(fecha) = Local.timestamp_opt(ts as i64, 0).single() else { return "?".into() };
    let dias = (fecha.date_naive() - Local::now().date_naive()).num_days();
    let dia = match dias {
        0 => tx("hoy", "today"),
        1 => tx("mañana", "tomorrow"),
        _ => fecha.format("%a %d").to_string(),
    };
    format!("{dia} {}", fecha.format("%H:%M"))
}

fn ayuda() -> ExitCode {
    let env = if cfg!(windows) { "luse env <id> | iex" } else { "eval \"$(luse env <id>)\"" };
    println!(
        "{}",
        tx(
            "Uso: luse [-v] [--json] [--forzar]\n     luse login [claude|codex|<id>]\n     luse terminal <claude|codex|id>    luse env <id> | iex\n     luse cuentas [agregar claude|codex] [nombre <id> [texto]] [login|usar|eliminar|on|off|mostrar|ocultar|subir|bajar <id>]\n     luse fresh-start [on|off] [--desde 6] [--hasta 18|todo] [--dias L-V|L,X,V|todos] [--cuentas claude,codex]\n     luse avisos [on|off|probar] [--servidor URL] [--tema X] [--token X] [--umbrales 80,95,100] [--eventos estado,fresh,fallo,uso,listo,sesion]",
            "Usage: luse [-v] [--json] [--force]\n       luse login [claude|codex|<id>]\n       luse terminal <claude|codex|id>    luse env <id> | iex\n       luse cuentas [agregar claude|codex] [nombre <id> [text]] [login|usar|eliminar|on|off|mostrar|ocultar|subir|bajar <id>]\n       luse fresh-start [on|off] [--desde 6] [--hasta 18|todo] [--dias L-V|0-4|todos] [--cuentas claude,codex]\n       luse avisos [on|off|test] [--servidor URL] [--tema X] [--token X] [--umbrales 80,95,100] [--eventos estado,fresh,fallo,uso,listo,sesion]",
        )
        .replace("luse env <id> | iex", env)
    );
    ExitCode::SUCCESS
}

fn reinicios(n: u64, vence: Option<f64>) -> String {
    let texto = match n {
        0 => return tx("sin reinicios disponibles", "no resets available"),
        1 => tx("1 reinicio disponible", "1 reset available"),
        _ => format!("{n} {}", tx("reinicios disponibles", "resets available")),
    };
    let Some(fecha) = vence.and_then(|t| Local.timestamp_opt(t as i64, 0).single()) else { return texto };
    let meses = tx("ene feb mar abr may jun jul ago sep oct nov dic", "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec");
    let mes = meses.split(' ').nth(fecha.month0() as usize).unwrap_or_default();
    let dia = fecha.day();
    format!("{texto}{}", if avisos::es_espanol() { format!(", vence el {dia} {mes}") } else { format!(", expires {mes} {dia}") })
}

fn porcentaje(valor: Option<f64>) -> String {
    valor.map(|v| format!("{}%", v.round())).unwrap_or_else(|| "–".into())
}

fn uso(args: &[String]) -> ExitCode {
    let tiene = |f: &str| args.iter().any(|a| a == f);
    let datos = uso::consultar(true, tiene("--forzar") || tiene("--force"));
    if tiene("--json") {
        println!("{}", serde_json::to_string(&datos).unwrap_or_default());
        return ExitCode::SUCCESS;
    }
    let etiqueta = |id: &str, d: &uso::Datos| if d.etiqueta.is_empty() { id.to_string() } else { d.etiqueta.clone() };
    let partes: Vec<String> =
        datos.iter().map(|(id, d)| format!("{} {}", etiqueta(id, d), d.sesion.map(|v| format!("{}%", v.round())).unwrap_or("–".into()))).collect();
    println!("{}", if partes.is_empty() { "–".into() } else { partes.join(" · ") });
    if tiene("-v") {
        for (id, d) in &datos {
            println!(
                "{}: {} {} ({} {}) · {} {}{}{}",
                etiqueta(id, d),
                tx("sesión", "session"),
                porcentaje(d.sesion),
                tx("reinicia", "resets"),
                d.reinicio.map(hora).unwrap_or_else(|| "?".into()),
                tx("semana", "week"),
                porcentaje(d.semana),
                d.reinicios.map(|n| format!(" · {}", reinicios(n, d.reinicios_vence))).unwrap_or_default(),
                if d.viejo { format!(" · {}", tx("sin conexión, dato anterior", "offline, last known value")) } else { String::new() }
            );
        }
        let estado = renovar::estado_json();
        if estado["activo"] == true {
            let proximo = estado["proximo"].as_f64().map(cuando).unwrap_or_else(|| "–".into());
            println!("Fresh Start: {} {proximo}", tx("próximo", "next"));
        }
    }
    ExitCode::SUCCESS
}

fn resolver(clave: &str) -> Option<cuentas::Cuenta> {
    let lista = cuentas::lista();
    lista
        .iter()
        .find(|c| c.id.eq_ignore_ascii_case(clave))
        .or_else(|| lista.iter().find(|c| c.servicio.eq_ignore_ascii_case(clave) && cuentas::predeterminada(c)))
        .or_else(|| lista.iter().find(|c| c.servicio.eq_ignore_ascii_case(clave)))
        .cloned()
}

fn terminal(args: &[String], imprimir: bool) -> ExitCode {
    let Some(cuenta) = args.first().and_then(|a| resolver(a)) else {
        eprintln!("{}", tx("Uso: luse terminal|env <claude|codex|id de cuenta>", "Usage: luse terminal|env <claude|codex|account id>"));
        return ExitCode::from(2);
    };
    let cfg = renovar::config();
    let Some(ruta) = ping::binario(&cuenta.servicio, &cfg) else {
        eprintln!("{} {}", cuenta.servicio, tx("no está instalado", "is not installed"));
        return ExitCode::FAILURE;
    };
    if imprimir {
        println!("{}", ping::entorno_terminal(&cuenta, &ruta));
        return ExitCode::SUCCESS;
    }
    match ping::abrir_terminal(&cuenta.id, &cfg) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn login(args: &[String]) -> ExitCode {
    let elegidas: Vec<Option<cuentas::Cuenta>> = if args.is_empty() {
        cuentas::lista().into_iter().filter(|c| c.activa).map(Some).collect()
    } else {
        args.iter().map(|a| resolver(a)).collect()
    };
    if elegidas.is_empty() || elegidas.iter().any(Option::is_none) {
        eprintln!("{}", tx("Uso: luse login [claude|codex|<id de cuenta>]", "Usage: luse login [claude|codex|<account id>]"));
        return ExitCode::from(2);
    }
    let cfg = renovar::config();
    let mut codigo = 0;
    for cuenta in elegidas.into_iter().flatten() {
        println!("{}", tx(&format!("Iniciando sesión en {}…", cuenta.id), &format!("Signing in to {}…", cuenta.id)));
        match ping::login(&cuenta.id, &cfg) {
            Ok(0) => {}
            Ok(_) => codigo = 1,
            Err(error) => {
                eprintln!(
                    "{}",
                    if error == "cli" {
                        tx(&format!("No se encontró la CLI de {}", cuenta.servicio), &format!("{} CLI not found", cuenta.servicio))
                    } else {
                        error
                    }
                );
                codigo = 1;
            }
        }
    }
    ExitCode::from(codigo)
}

fn listar_cuentas() -> ExitCode {
    let detalles = cuentas::detalles();
    if detalles.is_empty() {
        println!("{}", tx("Sin cuentas. Añade una con: luse cuentas agregar claude", "No accounts. Add one with: luse cuentas agregar claude"));
    }
    for (id, c) in detalles {
        let mut marcas = Vec::new();
        if c.predeterminada {
            marcas.push(tx("principal", "main"));
        }
        if !c.activa {
            marcas.push(tx("desactivada", "off"));
        }
        if !c.sesion {
            marcas.push(tx("sin sesión", "signed out"));
        }
        if !c.barra {
            marcas.push(tx("oculta", "hidden"));
        }
        println!(
            "{id:<12} {:<4} {}{}{}",
            c.iniciales,
            c.nombre,
            c.plan.map(|p| format!(" · {p}")).unwrap_or_default(),
            if marcas.is_empty() { String::new() } else { format!("  ({})", marcas.join(", ")) }
        );
    }
    ExitCode::SUCCESS
}

fn comando_cuentas(args: &[String]) -> ExitCode {
    let accion = args.first().map(String::as_str);
    let id = args.get(1).map(String::as_str);
    let cuenta = id.and_then(|i| cuentas::lista().into_iter().find(|c| c.id.eq_ignore_ascii_case(i)));
    match (accion, &cuenta) {
        (None | Some("lista" | "list"), _) => return listar_cuentas(),
        (Some("agregar" | "add"), _) => {
            let servicio = match id.map(str::to_ascii_lowercase).as_deref() {
                Some("claude") => "Claude",
                Some("codex") => "Codex",
                _ => return uso_cuentas(),
            };
            let resultado = cuentas::agregar(servicio);
            return match (resultado.ok, resultado.id) {
                (true, Some(nuevo)) => login(&[nuevo]),
                _ => {
                    eprintln!("{}", resultado.mensaje.unwrap_or_default());
                    ExitCode::FAILURE
                }
            };
        }
        (Some("login"), Some(c)) => return login(std::slice::from_ref(&c.id)),
        (Some("nombre" | "rename"), Some(c)) => {
            cuentas::editar(&json!({ &c.id: { "alias": args[2..].join(" ") } }));
        }
        (Some("eliminar" | "remove"), Some(c)) => {
            cuentas::eliminar(&c.id);
        }
        (Some("usar" | "use"), Some(c)) => {
            if let Err(error) = cuentas::usar(&c.id) {
                eprintln!("{error}");
                return ExitCode::FAILURE;
            }
        }
        (Some("on"), Some(c)) => {
            cuentas::activar(&json!({ &c.id: true }));
        }
        (Some("off"), Some(c)) => {
            let resultado = cuentas::activar(&json!({ &c.id: false }));
            if resultado[&c.id]["activa"] != false {
                eprintln!("{}", tx("Debe quedar al menos una cuenta activa", "At least one account must stay on"));
                return ExitCode::FAILURE;
            }
        }
        (Some("mostrar"), Some(c)) => {
            cuentas::editar(&json!({ &c.id: { "barra": true } }));
        }
        (Some("ocultar"), Some(c)) => {
            cuentas::editar(&json!({ &c.id: { "barra": false } }));
        }
        (Some(paso @ ("subir" | "bajar")), Some(c)) => {
            let mut ids: Vec<String> = cuentas::lista().into_iter().map(|c| c.id).collect();
            let i = ids.iter().position(|x| x == &c.id).unwrap_or_default();
            let j = if paso == "subir" { i.saturating_sub(1) } else { (i + 1).min(ids.len() - 1) };
            ids.swap(i, j);
            cuentas::ordenar(&ids);
        }
        _ => return uso_cuentas(),
    }
    listar_cuentas()
}

fn uso_cuentas() -> ExitCode {
    eprintln!(
        "{}",
        tx(
            "Uso: luse cuentas [agregar claude|codex] [nombre <id> [texto]] [login|usar|eliminar|on|off|mostrar|ocultar|subir|bajar <id>]",
            "Usage: luse cuentas [agregar claude|codex] [nombre <id> [text]] [login|usar|eliminar|on|off|mostrar|ocultar|subir|bajar <id>]"
        )
    );
    ExitCode::from(2)
}

fn valor<'a>(args: &'a [String], opcion: &str) -> Option<&'a str> {
    args.iter().position(|a| a == opcion).and_then(|i| args.get(i + 1)).map(String::as_str)
}

fn leer_dias(texto: &str) -> Option<Vec<u32>> {
    let texto = texto.trim().to_uppercase();
    if texto == "TODOS" || texto == "ALL" {
        return Some((0..7).collect());
    }
    let indice = |x: &str| {
        let x = x.trim();
        x.parse::<u32>().ok().or_else(|| DIAS.iter().position(|d| x.len() == 1 && x.starts_with(*d)).map(|i| i as u32))
    };
    let mut dias = Vec::new();
    for parte in texto.split(',') {
        let (a, b) = parte.split_once('-').unwrap_or((parte, parte));
        let (a, b) = (indice(a)?, indice(b)?);
        if a > b || b > 6 {
            return None;
        }
        dias.extend(a..=b);
    }
    dias.sort_unstable();
    dias.dedup();
    (!dias.is_empty()).then_some(dias)
}

fn fresh_start(args: &[String]) -> ExitCode {
    let tiene = |f: &str| args.iter().any(|a| a == f);
    let mut cambios = Map::new();
    if tiene("on") || tiene("activar") {
        cambios.insert("activo".into(), true.into());
    }
    if tiene("off") || tiene("desactivar") {
        cambios.insert("activo".into(), false.into());
    }
    let mut valido = true;
    if let Some(desde) = valor(args, "--desde") {
        match desde.split(':').next().and_then(|h| h.parse::<u32>().ok()) {
            Some(h) => {
                cambios.insert("desde".into(), h.into());
            }
            None => valido = false,
        }
    }
    if let Some(hasta) = valor(args, "--hasta") {
        let hasta = hasta.to_lowercase();
        match if ["todo", "all", "24"].contains(&hasta.as_str()) { Some(24) } else { hasta.split(':').next().and_then(|h| h.parse::<u32>().ok()) } {
            Some(h) => {
                cambios.insert("hasta".into(), h.into());
            }
            None => valido = false,
        }
    }
    if let Some(dias) = valor(args, "--dias") {
        match leer_dias(dias) {
            Some(d) => {
                cambios.insert("dias".into(), json!(d));
            }
            None => valido = false,
        }
    }
    if let Some(lista) = valor(args, "--cuentas") {
        let elegidas: Vec<String> = lista.split(',').map(|c| c.trim().to_lowercase()).collect();
        let mapa: Map<String, Value> = cuentas::lista()
            .into_iter()
            .map(|c| {
                let si = elegidas.contains(&c.id.to_lowercase()) || elegidas.contains(&c.servicio.to_lowercase());
                (c.id, si.into())
            })
            .collect();
        cambios.insert("cuentas".into(), mapa.into());
    }
    if !valido {
        eprintln!(
            "{}",
            tx(
                "Uso: luse fresh-start [on|off] [--desde 6] [--hasta 18|todo] [--dias L-V|L,X,V|todos] [--cuentas claude,codex]",
                "Usage: luse fresh-start [on|off] [--desde 6] [--hasta 18|todo] [--dias L-V|0-4|todos] [--cuentas claude,codex]"
            )
        );
        return ExitCode::from(2);
    }
    let e = if cambios.is_empty() { renovar::estado_json() } else { renovar::cambiar(&Value::Object(cambios.clone())) };
    for clave in ["desde", "hasta", "dias"] {
        if cambios.get(clave).is_some_and(|v| v != &e[clave]) {
            eprintln!("{}{clave}", tx("Valor no aplicado: ", "Value not applied: "));
        }
    }
    let activo = e["activo"] == true;
    let hasta = e["hasta"].as_u64().unwrap_or(24);
    let cuentas_activas: Vec<&str> =
        e["cuentas"].as_object().map(|m| m.iter().filter(|(_, v)| **v == true).map(|(k, _)| k.as_str()).collect()).unwrap_or_default();
    let dias: Vec<String> =
        e["dias"].as_array().map(|a| a.iter().filter_map(|d| DIAS.get(d.as_u64()? as usize)).map(char::to_string).collect()).unwrap_or_default();
    println!("Fresh Start: {}", if activo { tx("activo", "on") } else { tx("inactivo", "off") });
    println!("{}: {}", tx("Cuentas", "Accounts"), if cuentas_activas.is_empty() { "–".into() } else { cuentas_activas.join(", ") });
    println!(
        "{}: {:02}:00 – {} · {}",
        tx("Horario", "Schedule"),
        e["desde"].as_u64().unwrap_or(0),
        if hasta >= 24 { tx("todo el día", "all day") } else { format!("{hasta:02}:00") },
        if dias.is_empty() { "–".into() } else { dias.join(" ") }
    );
    let ventanas: Vec<String> = e["vista"]
        .as_array()
        .map(|v| v.iter().filter_map(|par| Some(format!("{}–{}", hora(par[0].as_f64()?), hora(par[1].as_f64()?)))).collect())
        .unwrap_or_default();
    println!("{}: {}", tx("Ventanas", "Windows"), ventanas.join(" · "));
    if activo {
        if let Some(proximo) = e["proximo"].as_f64() {
            println!("{}: {}", tx("Próximo", "Next"), cuando(proximo));
        }
    }
    if let Some(u) = e["historial"].as_array().and_then(|h| h.last()) {
        println!(
            "{}: {} {} {}{}{}",
            tx("Último", "Last"),
            if u["ok"] == true { "✓" } else { "✗" },
            u["cuenta"].as_str().unwrap_or(""),
            u["ts"].as_f64().map(cuando).unwrap_or_default(),
            u["tokens"].as_u64().map(|t| format!(" · {t} tokens")).unwrap_or_default(),
            u["error"].as_str().map(|e| format!(" · {e}")).unwrap_or_default()
        );
    }
    ExitCode::SUCCESS
}

fn imprimir_qr(filas: &[Value]) {
    let filas: Vec<Vec<bool>> = filas.iter().filter_map(Value::as_str).map(|f| f.chars().map(|c| c == '1').collect()).collect();
    let ancho = filas.first().map_or(0, Vec::len) + 4;
    let oscuro = |y: isize, x: isize| -> bool {
        y >= 2 && x >= 2 && filas.get(y as usize - 2).and_then(|f| f.get(x as usize - 2)).copied().unwrap_or(false)
    };
    for y in (0..filas.len() as isize + 4).step_by(2) {
        let linea: String = (0..ancho as isize)
            .map(|x| match (oscuro(y, x), oscuro(y + 1, x)) {
                (true, true) => ' ',
                (true, false) => '▄',
                (false, true) => '▀',
                (false, false) => '█',
            })
            .collect();
        println!("{linea}");
    }
}

fn comando_avisos(args: &[String]) -> ExitCode {
    let accion = args.first().filter(|a| !a.starts_with("--")).map(String::as_str);
    let opciones = if accion.is_some() { &args[1..] } else { args };
    let mut cambios = Map::new();
    let mut valido = matches!(accion, None | Some("on" | "off" | "probar" | "test"));
    for clave in ["servidor", "tema", "token"] {
        if let Some(v) = valor(opciones, &format!("--{clave}")) {
            cambios.insert(clave.into(), v.into());
        }
    }
    if let Some(v) = valor(opciones, "--umbrales") {
        match v.split(',').map(|u| u.trim().parse::<u32>()).collect::<Result<Vec<_>, _>>() {
            Ok(u) => {
                cambios.insert("umbrales".into(), json!(u));
            }
            Err(_) => valido = false,
        }
    }
    if let Some(v) = valor(opciones, "--eventos") {
        let elegidos: Vec<&str> = v.split(',').map(str::trim).collect();
        cambios.insert("eventos".into(), EVENTOS.iter().map(|e| (e.to_string(), Value::from(elegidos.contains(e)))).collect::<Map<_, _>>().into());
    }
    if let Some(a @ ("on" | "off")) = accion {
        cambios.insert("activo".into(), (a == "on").into());
    }
    if !valido {
        eprintln!(
            "{} [--servidor URL] [--tema X] [--token X] [--umbrales 80,95,100] [--eventos {}]",
            tx("Uso: luse avisos [on|off|probar]", "Usage: luse avisos [on|off|test]"),
            EVENTOS.join(",")
        );
        return ExitCode::from(2);
    }
    let e = if cambios.is_empty() {
        avisos::estado_json()
    } else {
        match avisos::configurar(&Value::Object(cambios)) {
            Ok(cambio) => {
                if cambio.probar {
                    avisos::probar();
                }
                cambio.estado
            }
            Err(error) => {
                eprintln!("{error}");
                return ExitCode::FAILURE;
            }
        }
    };
    if matches!(accion, Some("probar" | "test")) {
        if e["tema"].as_str().unwrap_or_default().is_empty() {
            eprintln!("{}", tx("Activa los avisos primero: luse avisos on", "Turn alerts on first: luse avisos on"));
            return ExitCode::FAILURE;
        }
        let ok = avisos::probar();
        println!("{}", if ok { tx("Aviso de prueba enviado", "Test alert sent") } else { tx("No se pudo enviar el aviso", "Could not send the alert") });
        if !ok {
            return ExitCode::FAILURE;
        }
    }
    let activo = e["activo"] == true;
    println!("{}{}", tx("Avisos: ", "Alerts: "), if activo { tx("activos", "on") } else { tx("apagados", "off") });
    if let Some(enlace) = e["enlace"].as_str().filter(|s| !s.is_empty()) {
        println!("{}{}", tx("Tema: ", "Topic: "), e["tema"].as_str().unwrap_or_default());
        if activo {
            println!("{}", tx("Escanéalo con tu celular para abrir el tema en ntfy:", "Scan it with your phone to open the topic in ntfy:"));
            imprimir_qr(e["qr"].as_array().map(Vec::as_slice).unwrap_or_default());
        }
        println!("{enlace}");
    }
    let umbrales: Vec<String> =
        e["umbrales"].as_array().map(|u| u.iter().filter_map(Value::as_u64).map(|u| format!("{u}%")).collect()).unwrap_or_default();
    println!("{}{}", tx("Umbrales: ", "Thresholds: "), umbrales.join(", "));
    let eventos: Vec<&str> =
        e["eventos"].as_object().map(|m| m.iter().filter(|(_, v)| **v == true).map(|(k, _)| k.as_str()).collect()).unwrap_or_default();
    println!("{}{}", tx("Eventos: ", "Events: "), eventos.join(", "));
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    luse_core::errores::capturar_panicos("CLI");
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a.starts_with("--")) {
        if let Some(codigo) = luse_core::cli::ejecutar(&args) {
            return ExitCode::from(codigo.clamp(0, 255) as u8);
        }
    }
    let resto = args.get(1..).unwrap_or_default();
    match args.first().map(String::as_str) {
        Some("-h" | "--help" | "ayuda" | "help") => ayuda(),
        Some("fresh-start" | "auto-inicio" | "autoinicio") => fresh_start(resto),
        Some("cuentas" | "accounts" | "servicios" | "services") => comando_cuentas(resto),
        Some("avisos" | "alerts") => comando_avisos(resto),
        Some("login" | "iniciar-sesion") => login(resto),
        Some("terminal") => terminal(resto, false),
        Some("env") => terminal(resto, true),
        Some(otro) if !otro.starts_with('-') => {
            eprintln!("{}: {otro}", tx("Comando desconocido", "Unknown command"));
            let _ = ayuda();
            ExitCode::from(2)
        }
        _ => uso(&args),
    }
}
