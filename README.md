<h1 align="center">LUSE</h1>

<p align="center">
  Tu uso de <b>Claude Code</b> y <b>Codex</b> en el panel de Linux o en la bandeja de Windows.<br>
  Arranca tus cuotas antes de empezar a trabajar y deja a tus agentes trabajando con la tapa cerrada.
</p>

<p align="center">
  <a href="https://github.com/aleff-eco/luseia/releases/latest"><img alt="Última versión" src="https://img.shields.io/github/v/release/aleff-eco/luseia?label=%C3%BAltima%20versi%C3%B3n&color=3b82f6"></a>
  <a href="https://github.com/aleff-eco/luseia/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/aleff-eco/luseia/actions/workflows/ci.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="Licencia MIT" src="https://img.shields.io/badge/licencia-MIT-22c55e"></a>
  <img alt="Linux" src="https://img.shields.io/badge/Linux-KDE%20%C2%B7%20GNOME%20%C2%B7%20XFCE%20%C2%B7%20Cinnamon%20%C2%B7%20MATE-64748b">
  <img alt="Windows 10 y 11" src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-64748b">
</p>

<p align="center">
  <img src="docs/panel.png" width="300" alt="Panel de LUSE con el uso de Claude y Codex, Close &amp; Go, Auto-inicio y recursos">
  &nbsp;&nbsp;
  <img src="docs/configuracion.png" width="300" alt="Configuración de LUSE: apariencia, recursos, auto-inicio y restablecer">
</p>

## Características

- **Uso en tiempo real** de las ventanas de 5 horas y semanal, con cuenta regresiva hasta cada reinicio. Cambia a naranja desde 80% y a rojo desde 95%.
- **Auto-inicio**: abre tu ventana de 5 horas a la hora que elijas para que se reinicie antes.
- **Close & Go**: cierra la tapa sin que la laptop se suspenda.
- **Recursos**: CPU, RAM y GPU del sistema y de LUSE; cada métrica se activa o desactiva por separado.
- **Configuración en el propio panel** con el botón de engranaje, y un botón **Restablecer** por si algo falla.
- **Inicio de sesión en un clic**: si Claude o Codex no tienen sesión, el panel muestra un botón que abre su inicio de sesión oficial (o cómo instalarlos).
- Dos diseños (número o círculo con el logo) y porcentaje usado o libre.
- Ligero: sin dependencias externas de Python, con caché y respeto de los límites de consulta.
- En español o inglés según el idioma del sistema.

## Compatibilidad

| Sistema | Uso | Auto-inicio | Close & Go | Configuración y recursos | Cómo aparece |
|---|:-:|:-:|:-:|:-:|---|
| **KDE Plasma 6** | ✅ | ✅ | ✅ | ✅ | Widget en el panel |
| **GNOME 45–50** | ✅ | ✅ | ✅ | ✅ | Extensión en la barra superior |
| **Cinnamon y MATE** | ✅ | ✅ | ✅ | Terminal | Applet de comando |
| **XFCE, Waybar, Polybar, i3** | ✅ | ✅ | ✅* | Terminal | Comando para el panel |
| **Windows 10 y 11** (beta) | ✅ | ✅ | ✅ | ✅ | Icono en la bandeja |

\* Close & Go ajusta automáticamente KDE, GNOME, XFCE, Cinnamon y MATE; en otros entornos bloquea la suspensión con `systemd-inhibit`.

Distros habituales: Ubuntu 24.04+, Kubuntu, Fedora, Debian 13, KDE neon, Linux Mint, Xubuntu y Arch Linux. Para Cinnamon, MATE, XFCE, Waybar, Polybar e i3 consulta [otros/README.md](otros/README.md).

## Instalación

### Linux

```bash
git clone https://github.com/aleff-eco/luseia.git && bash luseia/install.sh
```

- **KDE Plasma**: clic derecho en el panel → «Añadir widgets» → «LUSE».
- **GNOME**: cierra sesión y vuelve a entrar. Si no aparece, ejecuta `gnome-extensions enable ai-uso@aleffeco`.

Requisitos: Python 3.8 o posterior (probado en el CI con 3.8 y la última versión), systemd para Close & Go y el auto-inicio (sin systemd el panel lo indica y el resto funciona), y la CLI de `claude`, de `codex` o de ambas. Si una no tiene sesión, el panel ofrece el botón **Iniciar sesión**, que abre `claude auth login` o `codex login` en una terminal.

Para actualizar, ejecuta `git pull` en el repositorio y vuelve a lanzar `bash install.sh`.

### Windows

Descarga el instalador de la [última versión](https://github.com/aleff-eco/luseia/releases/latest) (`x64` para la mayoría de equipos, `arm64` para equipos con procesador ARM) y ejecútalo; no pide permisos de administrador. LUSE aparece en la bandeja con un anillo por cada IA con sesión iniciada, arranca con Windows y conecta la statusline de Claude Code.

## Auto-inicio

La ventana de 5 horas empieza con tu primer mensaje. Si empiezas a trabajar a las 8 pero LUSE la abre a las 6, se reinicia a las 11 en vez de a las 13, y sigue encadenando ventanas (11:00, 16:00…) mientras estés dentro del horario.

Configúralo con el engranaje del panel:

| Opción | Qué hace |
|---|---|
| Cuentas | Claude, Codex o ambas |
| Desde / Hasta | Hora del primer inicio y hasta cuándo encadenar ventanas («Todo el día» llega a medianoche) |
| Días | Días de la semana en que se activa |
| Despertar el equipo | Solo Windows: enciende el equipo suspendido para el ping |
| Vista previa | Las ventanas que resultan, por ejemplo `06:00–11:00 · 11:00–16:00 · 16:00–21:00` |

Cómo funciona:

- Envía el mensaje más pequeño posible con la CLI oficial, desde una carpeta vacía:
  - Claude: `claude -p` con Haiku, sin herramientas ni contexto, unos 700 tokens.
  - Codex: `codex exec` con el modelo más ligero, esfuerzo bajo y sin herramientas opcionales, unos 16 000 tokens, que no llegan al 1% de la cuota.
- Solo lo envía si no hay una ventana activa, un minuto después del reinicio y si el límite semanal no está agotado.
- La ventana de Claude se redondea a la hora en punto, así que conviene elegir horas exactas; la de Codex empieza en el minuto exacto del ping.
- Confirma el nuevo reinicio con la propia respuesta de la CLI, sin consultas extra, y reintenta a los 1, 2, 4… minutos si falla.
- Se programa por evento: un timer de systemd de usuario se despierta solo a la hora exacta (unas pocas veces al día), más un respaldo cada hora. Apagado no consume nada.
- El equipo debe estar encendido a esa hora; Close & Go evita que se suspenda.

## Close & Go

Activa el interruptor en el panel (o `close-go on`) y cierra la tapa: la pantalla se apaga, pero la laptop no se suspende y tus agentes siguen trabajando. Mientras está activo, el panel muestra un icono de laptop.

- En Linux bloquea la suspensión con `systemd-inhibit` y ajusta temporalmente el gestor de energía de KDE, XFCE, Cinnamon o MATE para que la tapa solo apague la pantalla.
- Con la tapa cerrada y sin cargador pasa al perfil de ahorro de energía; al abrir la tapa o conectar el cargador vuelve a tu perfil.
- En Windows cambia la acción de la tapa a «No hacer nada» con `powercfg` y mantiene el equipo despierto.
- Al desactivarlo restaura tu configuración. Se apaga solo si la batería baja al 10% sin cargador y no se mantiene tras reiniciar.

## Recursos

La parte inferior del panel muestra una tabla con CPU, RAM y GPU del sistema y de LUSE. Solo se mide con el panel abierto, cada 2 segundos; cerrado no consume nada.

| Fuente | KDE | GNOME | Windows |
|---|---|---|---|
| Sistema | Sensores de Plasma | `/proc`, `gpu_busy_percent` (AMD) o `nvidia-smi` | Contadores de rendimiento |
| LUSE | Comando `ai-uso`: CPU y GPU medias de la última hora y pico de RAM | Igual que KDE | La app completa, incluido WebView2 |

En Linux el widget vive dentro del proceso del panel y no se puede medir aparte. En GNOME con gráficos Intel la GPU del sistema aparece como «–».

## Restablecer

Si algo deja de funcionar, abre la configuración y pulsa **Restablecer** (pide confirmación). Apaga Close & Go y el auto-inicio, quita sus timers, borra la caché y el estado y vuelve a los valores de fábrica, conservando las rutas detectadas de `claude` y `codex`. En Windows además vuelve a conectar la statusline de Claude Code.

## Terminal

```console
$ ai-uso
Claude 9% · Codex 3%

$ ai-uso -v
Claude 9% · Codex 3%
Claude: sesión 9% (reinicia 14:30) · semana 41%
Codex: sesión 3% (reinicia 15:10) · semana 22%
```

| Comando | Qué hace |
|---|---|
| `ai-uso -v` | Detalle de sesión, semana y reinicios |
| `ai-uso --json` | Datos en JSON |
| `ai-uso --waybar` · `--genmon` | Formato para Waybar o el Monitor genérico de XFCE |
| `ai-uso --forzar` | Vuelve a consultar si el último dato tiene más de 1 minuto |
| `ai-uso --renovar-config '{"activo": true, "desde": 6, "dias": [0,1,2,3,4]}'` | Configura el auto-inicio (días de 0, lunes, a 6, domingo) |
| `ai-uso --renovar-estado` | Configuración, próximo inicio, ventanas e historial |
| `ai-uso --recursos` | Consumo de LUSE en la última hora |
| `ai-uso --restablecer` | Vuelve a los valores de fábrica |
| `close-go on` · `off` · `estado` | Activa, desactiva o consulta Close & Go |

## Cómo funciona y privacidad

LUSE lee las credenciales que Claude Code y Codex ya guardan en `~/.claude/.credentials.json` y `~/.codex/auth.json` y consulta los mismos datos que muestran `/usage` en Claude Code y `/status` en Codex. No renueva tokens ni envía datos a terceros. El auto-inicio, solo si lo activas, envía un «Di ok» a Claude o a Codex con su propia CLI, igual que si lo escribieras tú.

- Para Claude, la fuente principal es la statusline de Claude Code: el instalador añade `ai-uso --statusline` a `~/.claude/settings.json` (encadenando la tuya si ya tenías una) y cada respuesta actualiza el uso sin peticiones extra. La API solo se consulta cuando ese dato tiene más de 10 minutos.
- Las consultas de red se hacen como máximo cada 5 minutos por servicio y se guardan en `~/.cache/ai-uso.json`.
- Si el servicio limita las consultas, LUSE espera lo que indica `Retry-After` (de 1 minuto a 24 horas; sin esa cabecera, de 2 minutos a 1 hora), conserva el último dato y lo atenúa si tiene más de 15 minutos.
- Si la ventana de 5 horas ya se reinició, muestra 0% sin consultar.

Los endpoints consultados no son una API pública documentada y pueden cambiar sin aviso.

## Desinstalación

- **Linux**: desde el repositorio, `bash install.sh --desinstalar`. Desactiva Close & Go y el auto-inicio y elimina los comandos, los iconos, la caché, los timers y la integración de KDE o GNOME.
- **Windows**: desde «Aplicaciones instaladas». Restaura la statusline, la acción de la tapa y la tarea programada.

## Desarrollo

```bash
python3 -m unittest discover -s pruebas      # lógica de Linux
cd windows && cargo test -p luse-core        # lógica de Windows, con los mismos casos
```

Los casos de [pruebas/casos-renovar.json](pruebas/casos-renovar.json) se comparten entre Python y Rust para que ambas versiones decidan igual. GitHub Actions ejecuta las pruebas en cada push y pull request y adjunta el instalador de Windows como artefacto; al publicar una etiqueta `v*` crea el release con el instalador.

## Novedades de la 1.1.0

- Auto-inicio de cuotas para Claude y Codex, con horario y días.
- Versión para Windows 10 y 11 (beta).
- Configuración en el panel, recursos CPU, RAM y GPU, y botón Restablecer.
- Botón de inicio de sesión para Claude y Codex.
- Instalador de Windows para x64 y ARM64.
- Nuevo nombre: LUSE.

## Créditos y licencia

LUSE se distribuye bajo la [licencia MIT](LICENSE). Los logos proceden de [Lobe Icons](https://github.com/lobehub/lobe-icons) ([MIT](iconos/LICENSE)). Claude es una marca de Anthropic y Codex es una marca de OpenAI; LUSE no está afiliado a ninguna de las dos.
