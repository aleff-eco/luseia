# ai-uso en otros paneles

Instalación: script en `~/.local/bin/ai-uso`, iconos en `~/.local/share/ai-uso/iconos/{claude,codex}-symbolic.svg`. Requiere Python 3.8+.

## Waybar (Hyprland/Sway)

`~/.config/waybar/config.jsonc` (añade `"custom/ai-uso"` a `modules-right`):

```jsonc
"custom/ai-uso": {
  "exec": "~/.local/bin/ai-uso --waybar",
  "return-type": "json",
  "interval": 180,
  "on-click": "pkill -RTMIN+8 waybar",
  "signal": 8
}
```

`~/.config/waybar/style.css`:

```css
#custom-ai-uso.alto { color: #e5484d; }
#custom-ai-uso.viejo { opacity: 0.6; }
```

## XFCE (plugin Genmon)

Añade «Monitor genérico» al panel y en sus propiedades:

- Comando: `/home/TU_USUARIO/.local/bin/ai-uso --genmon` (Genmon no expande `~`)
- Periodo: `180` s

## Polybar

```ini
[module/ai-uso]
type = custom/script
exec = ~/.local/bin/ai-uso
interval = 180
click-left = notify-send "Uso IA" "$(~/.local/bin/ai-uso -v)"
```

## i3blocks

```ini
[ai-uso]
command=~/.local/bin/ai-uso
interval=180
```

## i3status-rust y otros (comando genérico)

```toml
[[block]]
block = "custom"
command = "~/.local/bin/ai-uso"
interval = 180
```

Cualquier panel que ejecute un comando periódico: `ai-uso` (texto), `ai-uso -v` (detalle), `ai-uso --json` (datos).
