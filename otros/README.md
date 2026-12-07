# LUSE en otros paneles

Instalación: script en `~/.local/bin/luse`, iconos en `~/.local/share/luse/iconos/{claude,codex}-symbolic.svg`. Requiere Python 3.8+.

## Waybar (Hyprland/Sway)

`~/.config/waybar/config.jsonc` (añade `"custom/luse"` a `modules-right`):

```jsonc
"custom/luse": {
  "exec": "~/.local/bin/luse --waybar",
  "return-type": "json",
  "interval": 180,
  "on-click": "pkill -RTMIN+8 waybar",
  "signal": 8
}
```

`~/.config/waybar/style.css`:

```css
#custom-luse.alto { color: #e5484d; }
#custom-luse.viejo { opacity: 0.6; }
```

## XFCE (plugin Genmon)

Añade «Monitor genérico» al panel y en sus propiedades:

- Comando: `/home/TU_USUARIO/.local/bin/luse --genmon` (Genmon no expande `~`)
- Periodo: `180` s

## Cinnamon (Linux Mint)

Instala el applet «Command Runner» desde Configuración del sistema → Applets → Descargar y configúralo con:

- Comando: `/home/TU_USUARIO/.local/bin/luse`
- Intervalo: `180` s

## MATE

Añade el applet «Comando» al panel (paquete `mate-applets`) con el comando `/home/TU_USUARIO/.local/bin/luse` e intervalo de `180` s.

## Close & Go en cualquier panel

Asigna un atajo de teclado o un lanzador a `close-go toggle`. Para saber si está activo: `close-go status`.

## Polybar

```ini
[module/luse]
type = custom/script
exec = ~/.local/bin/luse
interval = 180
click-left = notify-send "LUSE" "$(~/.local/bin/luse -v)"
```

## i3blocks

```ini
[luse]
command=~/.local/bin/luse
interval=180
```

## i3status-rust y otros (comando genérico)

```toml
[[block]]
block = "custom"
command = "~/.local/bin/luse"
interval = 180
```

Cualquier panel que ejecute un comando periódico: `luse` (texto), `luse -v` (detalle), `luse --json` (datos).
