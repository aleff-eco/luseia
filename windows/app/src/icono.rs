use resvg::{tiny_skia, usvg};
use tauri::image::Image;

const LADO: u32 = 32;
const CLAUDE: &[u8] = include_bytes!("../../../iconos/claude-symbolic.svg");
const CODEX: &[u8] = include_bytes!("../../../iconos/codex-symbolic.svg");
const LUSE: &[u8] = include_bytes!("../../../iconos/luse-symbolic.svg");
const MARCA_CLAUDE: [u8; 3] = [217, 119, 87];

pub fn logo(servicio: &str) -> &'static str {
    match servicio {
        "Claude" => include_str!("../../../iconos/claude-symbolic.svg"),
        "Codex" => include_str!("../../../iconos/codex-symbolic.svg"),
        "luse" => include_str!("../../../iconos/luse.svg"),
        "luse-symbolic" => include_str!("../../../iconos/luse-symbolic.svg"),
        "freshstart" => include_str!("../../../iconos/freshstart-symbolic.svg"),
        _ => include_str!("../../../iconos/closego-symbolic.svg"),
    }
}

fn tono(usado: Option<f64>) -> [u8; 3] {
    match usado {
        Some(v) if v >= 95.0 => [229, 72, 77],
        Some(v) if v >= 80.0 => [245, 159, 0],
        _ => [59, 130, 246],
    }
}

fn dibujar_logo(svg: &[u8], color: [u8; 3]) -> Option<tiny_skia::Pixmap> {
    let tree = usvg::Tree::from_data(svg, &usvg::Options::default(), &usvg::Resolvers::default()).ok()?;
    let lado = 16.0;
    let mut pixmap = tiny_skia::Pixmap::new(lado as u32, lado as u32)?;
    let escala = tiny_skia::Transform::from_scale(lado / tree.size().width(), lado / tree.size().height());
    resvg::render(&tree, escala, &mut pixmap.as_mut());
    for p in pixmap.pixels_mut() {
        let a = p.alpha() as u16;
        let canal = |c: u8| ((c as u16 * a) / 255) as u8;
        if let Some(nuevo) = tiny_skia::PremultipliedColorU8::from_rgba(canal(color[0]), canal(color[1]), canal(color[2]), p.alpha()) {
            *p = nuevo;
        }
    }
    Some(pixmap)
}

fn redondeado(margen: f32, radio: f32) -> Option<tiny_skia::Path> {
    let (a, b) = (margen, LADO as f32 - margen);
    let mut pb = tiny_skia::PathBuilder::new();
    pb.move_to(a + radio, a);
    pb.line_to(b - radio, a);
    pb.quad_to(b, a, b, a + radio);
    pb.line_to(b, b - radio);
    pb.quad_to(b, b, b - radio, b);
    pb.line_to(a + radio, b);
    pb.quad_to(a, b, a, b - radio);
    pb.line_to(a, a + radio);
    pb.quad_to(a, a, a + radio, a);
    pb.close();
    pb.finish()
}

fn dibujar_pastilla(pixmap: &mut tiny_skia::Pixmap, fondo: [u8; 3], usado: Option<f64>) {
    let mut pintura = tiny_skia::Paint { anti_alias: true, ..Default::default() };
    if let Some(ruta) = redondeado(0.5, 8.0) {
        pintura.set_color_rgba8(fondo[0], fondo[1], fondo[2], 255);
        pixmap.fill_path(&ruta, &pintura, tiny_skia::FillRule::Winding, tiny_skia::Transform::identity(), None);
    }
    if let (true, Some(ruta)) = (usado.is_some_and(|v| v >= 80.0), redondeado(1.5, 7.5)) {
        let [r, g, b] = tono(usado);
        pintura.set_color_rgba8(r, g, b, 255);
        let trazo = tiny_skia::Stroke { width: 3.0, ..Default::default() };
        pixmap.stroke_path(&ruta, &pintura, &trazo, tiny_skia::Transform::identity(), None);
    }
}

fn segmento(
    pixmap: &mut tiny_skia::Pixmap,
    pintura: &tiny_skia::Paint,
    ancho: f32,
    desde: (f32, f32),
    hasta: (f32, f32),
) {
    let mut pb = tiny_skia::PathBuilder::new();
    pb.move_to(desde.0, desde.1);
    pb.line_to(hasta.0, hasta.1);
    let Some(ruta) = pb.finish() else { return };
    let trazo = tiny_skia::Stroke { width: ancho, line_cap: tiny_skia::LineCap::Round, ..Default::default() };
    pixmap.stroke_path(&ruta, pintura, &trazo, tiny_skia::Transform::identity(), None);
}

fn patron(caracter: char) -> [u8; 5] {
    match caracter {
        'A' => [2, 5, 7, 5, 5], 'B' => [6, 5, 6, 5, 6], 'C' => [3, 4, 4, 4, 3],
        'D' => [6, 5, 5, 5, 6], 'E' => [7, 4, 6, 4, 7], 'F' => [7, 4, 6, 4, 4],
        'G' => [3, 4, 5, 5, 3], 'H' => [5, 5, 7, 5, 5], 'I' => [7, 2, 2, 2, 7],
        'J' => [1, 1, 1, 5, 2], 'K' => [5, 5, 6, 5, 5], 'L' => [4, 4, 4, 4, 7],
        'M' => [5, 7, 7, 5, 5], 'N' => [5, 7, 7, 7, 5], 'O' => [2, 5, 5, 5, 2],
        'P' => [6, 5, 6, 4, 4], 'Q' => [2, 5, 5, 3, 1], 'R' => [6, 5, 6, 5, 5],
        'S' => [3, 4, 2, 1, 6], 'T' => [7, 2, 2, 2, 2], 'U' => [5, 5, 5, 5, 7],
        'V' => [5, 5, 5, 5, 2], 'W' => [5, 5, 7, 7, 5], 'X' => [5, 5, 2, 5, 5],
        'Y' => [5, 5, 2, 2, 2], 'Z' => [7, 1, 2, 4, 7],
        '0' => [7, 5, 5, 5, 7], '1' => [2, 6, 2, 2, 7], '2' => [6, 1, 2, 4, 7],
        '3' => [6, 1, 2, 1, 6], '4' => [5, 5, 7, 1, 1], '5' => [7, 4, 6, 1, 6],
        '6' => [3, 4, 6, 5, 2], '7' => [7, 1, 2, 2, 2], '8' => [2, 5, 2, 5, 2],
        '9' => [2, 5, 3, 1, 6], _ => [0; 5],
    }
}

fn dibujar_iniciales(pixmap: &mut tiny_skia::Pixmap, iniciales: &str, frente: [u8; 3]) {
    let caracteres: Vec<char> = iniciales.chars().flat_map(char::to_uppercase).take(3).collect();
    let ancho = caracteres.len() as f32 * 4.0 - 1.0;
    let inicio = (LADO as f32 - ancho) / 2.0;
    let mut pintura = tiny_skia::Paint { anti_alias: false, ..Default::default() };
    pintura.set_color_rgba8(frente[0], frente[1], frente[2], 255);
    for (indice, caracter) in caracteres.into_iter().enumerate() {
        for (fila, bits) in patron(caracter).into_iter().enumerate() {
            for columna in 0..3 {
                if bits & (1 << (2 - columna)) != 0 {
                    if let Some(rectangulo) = tiny_skia::Rect::from_xywh(inicio + indice as f32 * 4.0 + columna as f32, 3.0 + fila as f32, 1.0, 1.0) {
                        pixmap.fill_rect(rectangulo, &pintura, tiny_skia::Transform::identity(), None);
                    }
                }
            }
        }
    }
}

fn dibujar_numero(pixmap: &mut tiny_skia::Pixmap, valor: Option<f64>, color: [u8; 3], compacto: bool) {
    let mut pintura = tiny_skia::Paint { anti_alias: true, ..Default::default() };
    pintura.set_color_rgba8(color[0], color[1], color[2], 255);
    let Some(valor) = valor.filter(|v| v.is_finite()) else {
        let y = if compacto { 19.0 } else { 16.0 };
        segmento(pixmap, &pintura, 3.5, (9.0, y), (23.0, y));
        return;
    };
    let texto = valor.clamp(0.0, 100.0).round().to_string();
    let (ancho, espacio, trazo) = match texto.len() {
        1 => (16.0, 0.0, 3.8),
        2 => (12.0, 2.0, 3.0),
        _ => (8.0, 1.5, 2.2),
    };
    let total = ancho * texto.len() as f32 + espacio * texto.len().saturating_sub(1) as f32;
    let inicio = (LADO as f32 - total) / 2.0;
    let segmentos = [
        [true, true, true, true, true, true, false],
        [false, true, true, false, false, false, false],
        [true, true, false, true, true, false, true],
        [true, true, true, true, false, false, true],
        [false, true, true, false, false, true, true],
        [true, false, true, true, false, true, true],
        [true, false, true, true, true, true, true],
        [true, true, true, false, false, false, false],
        [true, true, true, true, true, true, true],
        [true, true, true, true, false, true, true],
    ];
    for (i, caracter) in texto.chars().enumerate() {
        let x = inicio + i as f32 * (ancho + espacio);
        let izquierda = x + trazo * 0.5;
        let derecha = if caracter == '1' { x + ancho / 2.0 } else { x + ancho - trazo * 0.5 };
        let arriba = if compacto { 10.0 } else { 4.0 };
        let medio = if compacto { 19.0 } else { 16.0 };
        let abajo = 28.0;
        let lineas = [
            ((izquierda, arriba), (derecha, arriba)),
            ((derecha, arriba + trazo * 0.5), (derecha, medio - trazo * 0.5)),
            ((derecha, medio + trazo * 0.5), (derecha, abajo - trazo * 0.5)),
            ((izquierda, abajo), (derecha, abajo)),
            ((izquierda, medio + trazo * 0.5), (izquierda, abajo - trazo * 0.5)),
            ((izquierda, arriba + trazo * 0.5), (izquierda, medio - trazo * 0.5)),
            ((izquierda, medio), (derecha, medio)),
        ];
        for (visible, (desde, hasta)) in segmentos[caracter.to_digit(10).unwrap_or_default() as usize].iter().zip(lineas) {
            if *visible {
                segmento(pixmap, &pintura, trazo, desde, hasta);
            }
        }
    }
}

fn dibujar_circulo(pixmap: &mut tiny_skia::Pixmap, servicio: &str, valor: Option<f64>, usado: Option<f64>, frente: [u8; 3]) {
    let centro = LADO as f32 / 2.0;
    let radio = centro - 2.5;
    let trazo = tiny_skia::Stroke { width: 3.0, line_cap: tiny_skia::LineCap::Round, ..Default::default() };
    let mut pintura = tiny_skia::Paint { anti_alias: true, ..Default::default() };

    if let Some(circulo) = tiny_skia::PathBuilder::from_circle(centro, centro, radio) {
        pintura.set_color_rgba8(frente[0], frente[1], frente[2], 60);
        pixmap.stroke_path(&circulo, &pintura, &trazo, tiny_skia::Transform::identity(), None);
    }
    let barrido = valor.unwrap_or(0.0).clamp(0.0, 100.0) / 100.0 * 360.0;
    if barrido > 0.0 {
        let mut pb = tiny_skia::PathBuilder::new();
        let pasos = (barrido / 3.0).ceil().max(1.0) as usize;
        for i in 0..=pasos {
            let angulo = (-90.0 + barrido * i as f64 / pasos as f64).to_radians();
            let (x, y) = (centro + radio * angulo.cos() as f32, centro + radio * angulo.sin() as f32);
            if i == 0 { pb.move_to(x, y) } else { pb.line_to(x, y) }
        }
        if let Some(arco) = pb.finish() {
            let [r, g, b] = tono(usado);
            pintura.set_color_rgba8(r, g, b, 255);
            pixmap.stroke_path(&arco, &pintura, &trazo, tiny_skia::Transform::identity(), None);
        }
    }
    let svg = match servicio {
        "Codex" => CODEX,
        "LUSE" => LUSE,
        _ => CLAUDE,
    };
    if let Some(logo) = dibujar_logo(svg, frente) {
        pixmap.draw_pixmap(8, 8, logo.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
    }
}

pub fn dibujar(
    servicio: &str,
    valor: Option<f64>,
    usado: Option<f64>,
    iniciales: Option<&str>,
    multiple: bool,
    claro: bool,
    circulo: bool,
) -> Image<'static> {
    let mut pixmap = tiny_skia::Pixmap::new(LADO, LADO).expect("tamaño válido");
    let frente = if claro { [32, 32, 32] } else { [240, 240, 240] };
    if circulo || servicio == "LUSE" {
        dibujar_circulo(&mut pixmap, servicio, valor, usado, frente);
    } else {
        let (fondo, texto) = match servicio {
            "Claude" => (MARCA_CLAUDE, [255, 255, 255]),
            _ if claro => (frente, [255, 255, 255]),
            _ => (frente, [24, 24, 24]),
        };
        dibujar_pastilla(&mut pixmap, fondo, usado);
        if multiple {
            dibujar_iniciales(&mut pixmap, iniciales.unwrap_or_default(), texto);
        }
        dibujar_numero(&mut pixmap, valor, texto, multiple);
    }
    let rgba = pixmap
        .pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect();
    Image::new_owned(rgba, LADO, LADO)
}

#[cfg(windows)]
pub fn tema_claro() -> bool {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    let ancho = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let clave = ancho("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
    let valor = ancho("SystemUsesLightTheme");
    let mut dato: u32 = 0;
    let mut tam: u32 = 4;
    let r = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            clave.as_ptr(),
            valor.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            &mut dato as *mut u32 as *mut _,
            &mut tam,
        )
    };
    r == 0 && dato == 1
}

#[cfg(target_os = "macos")]
pub fn tema_claro() -> bool {
    std::process::Command::new("/usr/bin/defaults")
        .args(["read", "-g", "AppleInterfaceStyle"])
        .output()
        .is_ok_and(|s| !String::from_utf8_lossy(&s.stdout).trim().eq_ignore_ascii_case("dark"))
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn tema_claro() -> bool {
    false
}
