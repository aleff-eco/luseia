# Luseia

Consulta el porcentaje usado de Claude Code y Codex directamente en el panel de Linux, y deja a tus agentes trabajando con la tapa cerrada.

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
- Se muestra en español o inglés según el idioma del sistema.
- **Close & Go**: un interruptor para cerrar la tapa sin que la laptop se suspenda.

## Close & Go

Activa el interruptor en el menú del widget (o `close-go on`) y cierra la tapa: la pantalla se apaga, pero la laptop no se suspende y tus agentes siguen trabajando. Mientras está activo, el panel muestra un icono de laptop.

- Bloquea la suspensión por tapa e inactividad con `systemd-inhibit` y ajusta temporalmente el gestor de energía de KDE, XFCE, Cinnamon o MATE para que la tapa solo apague la pantalla.
- Con la tapa cerrada y sin cargador pasa al perfil de ahorro de energía; al abrir la tapa o conectar el cargador vuelve a tu perfil.
- Al desactivarlo (`close-go off`) restaura tu configuración y tu perfil de energía anteriores.
- Se desactiva solo si la batería baja al 10% sin cargador, y no se mantiene tras reiniciar.

```console
$ close-go on       # activar
$ close-go off      # desactivar
$ close-go estado   # activo | inactivo
```

## Compatibilidad

| Escritorio | Distros habituales | Cómo aparece |
|---|---|---|
| KDE Plasma 6 | Kubuntu, Fedora KDE, KDE neon, Arch Linux | Widget «Luseia» en el panel |
| GNOME 45–50 | Ubuntu 24.04+, Fedora, Debian 13 | Extensión en la barra superior |
| Cinnamon, MATE | Linux Mint, Ubuntu MATE | Applet de comando; consulta [otros/README.md](otros/README.md) |
| XFCE, Waybar, Polybar, i3 | Xubuntu, Arch Linux y derivadas | Comando para el panel; consulta [otros/README.md](otros/README.md) |

## Requisitos

- Python 3.8 o posterior.
- systemd para Close & Go (Ubuntu, Fedora, Debian, Arch, Mint, openSUSE y la mayoría de distros).
- Sesión iniciada en `claude`, en `codex` o en ambos. Solo se muestra la IA con sesión iniciada.

## Instalación

```bash
git clone https://github.com/aleff-eco/luseia.git && bash luseia/install.sh
```

Después de instalar:

- KDE Plasma: haz clic derecho en el panel, elige «Añadir widgets» y añade «Luseia».
- GNOME: cierra la sesión y vuelve a entrar. Si la extensión no queda activa, ejecuta `gnome-extensions enable ai-uso@aleffeco`.

El instalador copia los comandos `ai-uso` y `close-go` en `~/.local/bin/` y los iconos en `~/.local/share/ai-uso/iconos/`.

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

`--forzar` vuelve a consultar si la última consulta tiene más de 1 minuto, salvo que el servicio haya pedido esperar. Las opciones `--waybar` y `--genmon` generan el formato que esperan esos paneles.

## Cómo funciona y privacidad

Luseia lee las credenciales que Claude Code y Codex ya guardan en `~/.claude/.credentials.json` y `~/.codex/auth.json`. Consulta los mismos datos de uso que muestran `/usage` en Claude Code y `/status` en Codex; no renueva tokens ni envía datos a terceros.

Para Claude, la fuente principal es la propia statusline de Claude Code: el instalador añade `ai-uso --statusline` a `~/.claude/settings.json` (encadenando tu statusline si ya tenías una) y cada respuesta de Claude Code actualiza el uso sin ninguna petición extra. La API solo se consulta cuando ese dato tiene más de 10 minutos.

Las consultas de red se hacen como máximo cada 5 minutos por servicio y se guardan en `~/.cache/ai-uso.json`. Si el servicio limita las consultas, Luseia espera lo que indica `Retry-After` (mínimo 1 minuto, máximo 24 horas; sin esa cabecera, de 2 minutos a 1 hora), conserva el último dato y lo atenúa si tiene más de 15 minutos. Si la ventana de 5 horas ya se reinició, muestra 0% sin consultar.

Los endpoints consultados no son una API pública documentada y pueden cambiar sin aviso.

## Desinstalación

Desde el repositorio clonado:

```bash
bash install.sh --desinstalar
```

Esto desactiva Close & Go y elimina los comandos, los iconos, la caché y la integración instalada para KDE o GNOME.

## Créditos de iconos

Los iconos proceden de [Lobe Icons](https://github.com/lobehub/lobe-icons) y se distribuyen bajo la licencia MIT. Claude es una marca de Anthropic y Codex es una marca de OpenAI.

## Licencia

Luseia se distribuye bajo la [licencia MIT](LICENSE).
