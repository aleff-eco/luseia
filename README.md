# Luseia

Consulta el porcentaje usado de Claude Code y Codex directamente en el panel de Linux.

## Vista rápida

```text
Número:  ✳ 9%  ⌘ 3%
Círculo: (✳)   (⌘)
```

## Características

- Dos diseños: número y círculo con el logo dentro.
- Muestra el porcentaje usado o libre.
- Detalla los límites de sesión de 5 horas y semanal, con cuenta regresiva hasta cada reinicio.
- Cambia a naranja desde 80% usado y a rojo desde 95%.
- Usa caché, espera entre reintentos y respeta los límites de consulta.
- No requiere dependencias externas de Python.

## Compatibilidad

| Escritorio | Distros habituales | Cómo aparece |
|---|---|---|
| KDE Plasma 6 | Kubuntu, Fedora KDE, KDE neon, Arch Linux | Widget «Luseia» en el panel |
| GNOME 45–50 | Ubuntu 24.04+, Fedora, Debian 13 | Extensión en la barra superior |
| XFCE, Waybar, Polybar, i3 | Xubuntu, Arch Linux y derivadas | Comando para el panel; consulta [otros/README.md](otros/README.md) |

## Requisitos

- Python 3.8 o posterior.
- Una sesión iniciada en `claude` y otra en `codex`. Si falta alguna, su valor aparece como `–`.

## Instalación

```bash
git clone https://github.com/aleff-eco/luseia.git && bash luseia/install.sh
```

Después de instalar:

- KDE Plasma: haz clic derecho en el panel, elige «Añadir widgets» y añade «Luseia».
- GNOME: cierra la sesión y vuelve a entrar. Si la extensión no queda activa, ejecuta `gnome-extensions enable ai-uso@aleffeco`.

El instalador copia el comando en `~/.local/bin/ai-uso` y los iconos en `~/.local/share/ai-uso/iconos/`.

## Uso desde terminal

```console
$ ai-uso
Claude 9% · Codex 3%

$ ai-uso -v
Claude 9% · Codex 3%
Claude: sesión 9% (reinicia 14:30) · semana 41%
Codex: sesión 3% (reinicia 15:10) · semana 22%

$ ai-uso --json
{"Claude":{"sesion":9,"semana":41,"reinicio":1795804200,"reinicio_semana":1796202000,"actualizado":1795795200},"Codex":{"sesion":3,"semana":22,"reinicio":1795806600,"reinicio_semana":1796288400,"actualizado":1795795200}}

$ ai-uso --waybar
{"text":"Claude 9% · Codex 3%","tooltip":"Claude: sesión 9% (reinicia 14:30) · semana 41%\nCodex: sesión 3% (reinicia 15:10) · semana 22%","class":[],"percentage":9}

$ ai-uso --genmon
<txt>Claude 9% · Codex 3%</txt><tool>Claude: sesión 9% (reinicia 14:30) · semana 41%
Codex: sesión 3% (reinicia 15:10) · semana 22%</tool><txtclick>/home/usuario/.local/bin/ai-uso --genmon</txtclick>

$ ai-uso --forzar
Claude 9% · Codex 3%
```

`--forzar` omite la caché reciente y solicita una actualización. Las opciones `--waybar` y `--genmon` generan el formato que esperan esos paneles.

## Cómo funciona y privacidad

Luseia lee las credenciales que Claude Code y Codex ya guardan en `~/.claude/.credentials.json` y `~/.codex/auth.json`. Consulta los mismos datos de uso que muestran `/usage` en Claude Code y `/status` en Codex; no renueva tokens ni envía datos a terceros.

Los resultados se guardan durante 60 segundos en `~/.cache/ai-uso.json`. Si una consulta falla, conserva el último dato, lo muestra atenuado y espera antes de volver a intentarlo.

Los endpoints consultados no son una API pública documentada y pueden cambiar sin aviso.

## Desinstalación

Desde el repositorio clonado:

```bash
bash install.sh --desinstalar
```

Esto elimina el comando, los iconos, la caché y la integración instalada para KDE o GNOME.

## Créditos de iconos

Los iconos proceden de [Lobe Icons](https://github.com/lobehub/lobe-icons) y se distribuyen bajo la licencia MIT. Claude es una marca de Anthropic y Codex es una marca de OpenAI.

## Licencia

Luseia se distribuye bajo la [licencia MIT](LICENSE).
