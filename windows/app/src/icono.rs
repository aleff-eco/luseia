use resvg::{tiny_skia, usvg};
use tauri::image::Image;

const LADO: u32 = 32;
const CLAUDE: &[u8] = include_bytes!("../../../iconos/claude-symbolic.svg");
const CODEX: &[u8] = include_bytes!("../../../iconos/codex-symbolic.svg");

pub fn logo(servicio: &str) -> &'static str {
    match servicio {
        "Claude" => include_str!("../../../iconos/claude-symbolic.svg"),
        "Codex" => include_str!("../../../iconos/codex-symbolic.svg"),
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
    let tree = usvg::Tree::from_data(svg, &usvg::Options::default()).ok()?;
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

pub fn dibujar(servicio: &str, valor: Option<f64>, usado: Option<f64>, claro: bool) -> Image<'static> {
    let mut pixmap = tiny_skia::Pixmap::new(LADO, LADO).expect("tamaño válido");
    let frente = if claro { [32, 32, 32] } else { [240, 240, 240] };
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
    let svg = if servicio == "Codex" { CODEX } else { CLAUDE };
    if let Some(logo) = dibujar_logo(svg, frente) {
        pixmap.draw_pixmap(8, 8, logo.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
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

#[cfg(not(windows))]
pub fn tema_claro() -> bool {
    false
}
