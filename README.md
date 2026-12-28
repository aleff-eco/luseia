<p align="center"><img src="docs/logo.svg" width="96" alt="Logo de LUSE"></p>

<h1 align="center">LUSE</h1>

<p align="center">
  Tu uso de <b>Claude Code</b> y <b>Codex</b> en el panel de Linux, en la bandeja de Windows o en la barra de menús de macOS.<br>
  Arranca tus cuotas antes de empezar a trabajar y deja a tus agentes trabajando con la tapa cerrada.
</p>

<p align="center">
  <a href="https://github.com/aleff-eco/luseia/releases/latest"><img alt="Última versión" src="https://img.shields.io/github/v/release/aleff-eco/luseia?label=%C3%BAltima%20versi%C3%B3n&color=3b82f6"></a>
  <a href="https://github.com/aleff-eco/luseia/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/aleff-eco/luseia/actions/workflows/ci.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="Licencia MIT" src="https://img.shields.io/badge/licencia-MIT-22c55e"></a>
  <img alt="Linux" src="https://img.shields.io/badge/Linux-KDE%20%C2%B7%20GNOME%20%C2%B7%20XFCE%20%C2%B7%20Cinnamon%20%C2%B7%20MATE-64748b">
  <img alt="Windows 10 y 11" src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-64748b">
  <img alt="macOS 11 o posterior" src="https://img.shields.io/badge/macOS-11%2B-64748b">
  <img alt="Visitas" src="https://visitor-badge.laobi.icu/badge?page_id=aleff-eco.luseia&left_text=visitas&right_color=%233b82f6">
</p>

<p align="center">
  <img src="docs/panel.png" width="300" alt="Panel de LUSE con el uso de Claude y Codex, Close &amp; Go, Fresh Start y recursos">
  &nbsp;&nbsp;
  <img src="docs/configuracion.png" width="300" alt="Configuración de LUSE, pestaña General: servicios, apariencia, recursos y restablecer">
</p>

## Características

- **Uso en tiempo real** de las ventanas de 5 horas y semanal, con cuenta regresiva hasta cada reinicio. Cambia a naranja desde 80% y a rojo desde 95%.
- **Fresh Start**: abre tu ventana de 5 horas a la hora que elijas para que se reinicie antes.
- **Close & Go**: cierra la tapa sin que la laptop se suspenda.
- **Recursos**: CPU, RAM y GPU del sistema y de LUSE; cada métrica se activa o desactiva por separado.
- **Configuración en el propio panel** con el botón de engranaje, ordenada en tres pestañas (General, Fresh Start y Avisos), y un botón **Restablecer** por si algo falla.
- **Avisos al celular** con la app gratuita [ntfy](https://ntfy.sh): Fresh Start, uso al 80/95/100 %, refresco listo y sesión vencida.
- **Varias cuentas**: usa una sola cuenta o varias de Claude y de Codex, cada una con sus iniciales junto al icono. Añade, cambia la cuenta de la terminal o cierra sesión con un clic.
- **Inicio de sesión en un clic**: si Claude o Codex no tienen sesión o se venció, el panel lo indica y muestra un botón que abre su inicio de sesión oficial (o cómo instalarlos).
- Dos diseños (número o círculo con el logo, también en la bandeja de Windows y la barra de menús de macOS) y porcentaje usado o libre.
- Ligero: sin dependencias externas de Python, con caché y respeto de los límites de consulta.
- En español o inglés según el idioma del sistema.

## Compatibilidad

| Sistema | Uso | Fresh Start | Close & Go | Avisos | Configuración y recursos | Cómo aparece |
|---|:-:|:-:|:-:|:-:|:-:|---|
| **KDE Plasma 6** | ✅ | ✅ | ✅ | ✅ | ✅ | Widget en el panel |
| **GNOME 42–50** | ✅ | ✅ | ✅ | ✅ | ✅ | Extensión en la barra superior (42–44 en formato clásico) |
| **Cinnamon y MATE** | ✅ | ✅ | ✅ | ✅ | Terminal | Applet de comando |
| **XFCE, Waybar, Polybar, i3** | ✅ | ✅ | ✅* | ✅ | Terminal | Comando para el panel |
| **Servidor sin escritorio** | ✅ | ✅ | – | ✅ | Terminal | `luse` y `luse avisos` |
| **Windows 10 y 11** (beta) | ✅ | ✅ | ✅ | ✅ | ✅ | Icono en la bandeja |
| **macOS 11 o posterior** (beta) | ✅ | ✅ | ✅ | ✅ | ✅** | Icono en la barra de menús |

\* Close & Go ajusta automáticamente KDE, GNOME, XFCE, Cinnamon y MATE; en otros entornos bloquea la suspensión con `systemd-inhibit` o `elogind-inhibit`.
\** En macOS, los recursos muestran CPU y RAM; la GPU no está disponible.

Funciona con o sin systemd (Alpine, Void, Gentoo con OpenRC, Devuan…) y también en servidores sin escritorio; consulta [Servidor](#servidor).

Distros habituales: Ubuntu 22.04+, Kubuntu 25.04+, Fedora, Debian 12+ (GNOME), KDE neon, Linux Mint, Xubuntu y Arch Linux. Para Cinnamon, MATE, XFCE, Waybar, Polybar e i3 consulta [otros/README.md](otros/README.md).

## Instalación

### Linux

```bash
git clone https://github.com/aleff-eco/luseia.git && bash luseia/install.sh
```

- **KDE Plasma**: clic derecho en el panel → «Añadir widgets» → «LUSE».
- **GNOME**: cierra sesión y vuelve a entrar. Si no aparece, ejecuta `gnome-extensions enable luse@aleffeco`.

Requisitos: Python 3.8 o posterior (probado en el CI con 3.8 y la última versión) y la CLI de `claude`, de `codex` o de ambas. systemd es opcional. Si una no tiene sesión, el panel ofrece el botón **Iniciar sesión**, que abre `claude auth login` o `codex login` en una terminal.

Para actualizar, ejecuta `git pull` en el repositorio y vuelve a lanzar `bash install.sh`.

### Servidor

En un servidor sin escritorio, el mismo instalador detecta que no hay entorno gráfico (o úsalo con `bash install.sh --servidor`):

- Instala `luse`, `close-go` y la statusline de Claude Code.
- Activa `loginctl enable-linger` para que el Fresh Start siga funcionando aunque cierres la sesión SSH.

Inicia sesión en Claude Code y Codex desde la propia terminal del servidor, aunque no tenga navegador:

```console
$ luse login
Iniciando sesión en Claude…
Iniciando sesión en Codex…
```

- Con escritorio, LUSE abre tu navegador. Si no se abre, o si prefieres el celular, usa el enlace o escanea el **QR** que aparece debajo.
- **Claude** te da al final un código largo. No hace falta escribirlo: junto al primero aparece un segundo QR que abre un tema de ntfy de un solo uso; pega ahí el código, envíalo y la terminal lo recibe sola. También puedes pegarlo o escribirlo en la terminal.
- **Codex** usa el inicio con código de dispositivo (`codex login --device-auth`): abre el enlace, escribe el código que muestra la terminal y la sesión llega sola en cuanto autorizas. Si tu cuenta no lo permite, LUSE vuelve al inicio en el navegador.
- `luse login codex` inicia solo uno. Si la CLI no está instalada, te dice cómo instalarla.

El código de Claude viaja por ntfy (o por tu servidor ntfy, si configuraste uno), pero no sirve sin la llave que se queda en tu servidor, y solo se puede usar una vez.

La ventana de 5 horas es de la cuenta, no del equipo: si el servidor la inicia a las 6:00, te sirve igual en tu laptop. Deja el Fresh Start activo solo en el servidor.

Después, todo se maneja desde la terminal:

```console
$ luse -v
Claude 37% · Codex 12%
Claude: sesión 37% (reinicia 19:00) · semana 14%
Codex: sesión 12% (reinicia 20:41) · semana 37%
Fresh Start: próximo hoy 19:00

$ luse fresh-start on --desde 6 --dias L-V --cuentas claude,codex
Fresh Start: activo (systemd)
Cuentas: Claude, Codex
Horario: 06:00 – todo el día · L M X J V
Ventanas: 06:00–11:00 · 11:00–16:00 · 16:00–21:00 · 21:00–02:00
Próximo: mañana 06:00

$ luse avisos on
Avisos: activos
Tema: luse-4ab1dd81c43fa929208e
```

No abre puertos ni interfaces web: todo pasa por la terminal, y con `luse avisos on` recibes en el celular lo que pasa en el servidor.

### Windows

Descarga el instalador de la [última versión](https://github.com/aleff-eco/luseia/releases/latest) (`x64` para la mayoría de equipos, `arm64` para equipos con procesador ARM) y ejecútalo; no pide permisos de administrador. LUSE aparece en la bandeja con el porcentaje de cada IA con sesión iniciada, en una pastilla con su color (naranja para Claude, blanca o negra para Codex según la barra) que se bordea de ámbar al 80 % y de rojo al 95 % (o un anillo con el logo, si lo prefieres). Al pasar el mouse ves la sesión, la hora de reinicio y la semana; arranca con Windows y conecta la statusline de Claude Code.

El instalador también agrega el comando `luse` a la terminal (PowerShell o CMD): `luse`, `luse -v`, `luse login`, `luse cuentas`, `luse fresh-start` y `luse avisos` funcionan igual que en Linux. Abre una terminal nueva después de instalar para que lo encuentre.

### macOS

En la Terminal:

```bash
curl -fsSL https://github.com/aleff-eco/luseia/releases/latest/download/macos.sh | sh
```

Descarga la versión para tu Mac (Apple Silicon o Intel), comprueba su SHA256, la instala en `~/Applications/LUSE.app` y la abre; no pide permisos de administrador. LUSE no tiene firma de Apple, por eso se instala desde la terminal: así macOS no la bloquea como haría con una descarga desde el navegador. Aparece en la barra de menús, se abre al iniciar sesión, conecta la statusline de Claude Code y agrega el comando `luse` en `~/.local/bin`. Para actualizar, LUSE avisa en el panel o vuelve a ejecutar el mismo comando.

## Fresh Start

La ventana de 5 horas empieza con tu primer mensaje. Si empiezas a trabajar a las 8 pero LUSE la abre a las 6, se reinicia a las 11 en vez de a las 13, y sigue encadenando ventanas (11:00, 16:00…) mientras estés dentro del horario.

Configúralo en la pestaña **Fresh Start** del engranaje:

<p align="center"><img src="docs/fresh-start.png" width="300" alt="Pestaña Fresh Start: cuentas, horario, días y ventanas"></p>

| Opción | Qué hace |
|---|---|
| Cuentas | Claude, Codex o ambas. Por defecto, las que tienen sesión iniciada; si eliges a mano, se respeta tu elección |
| Desde / Hasta | Hora del primer inicio y hasta cuándo encadenar ventanas («Todo el día» llega a medianoche) |
| Días | Días de la semana en que se activa |
| Vista previa | Las ventanas que resultan, por ejemplo `06:00–11:00 · 11:00–16:00 · 16:00–21:00` |

Cómo funciona:

- Envía el mensaje más pequeño posible con la CLI oficial, desde una carpeta vacía:
  - Claude: `claude -p` con Haiku, sin herramientas ni contexto, unos 700 tokens.
  - Codex: `codex exec` con el modelo más ligero, esfuerzo bajo y sin herramientas opcionales, unos 16 000 tokens, que no llegan al 1% de la cuota.
- Solo lo envía si no hay una ventana activa, un minuto después del reinicio y si el límite semanal no está agotado.
- La ventana de Claude se redondea a la hora en punto, así que conviene elegir horas exactas; la de Codex empieza en el minuto exacto del ping.
- Confirma el nuevo reinicio con la propia respuesta de la CLI, sin consultas extra, y reintenta a los 1, 2, 4… minutos si falla.
- Se programa por evento: un timer de systemd de usuario se despierta solo a la hora exacta (unas pocas veces al día), más un respaldo cada hora. Sin systemd usa un proceso ligero que duerme hasta la hora exacta y arranca con la sesión gráfica o con `cron` al reiniciar. Apagado no consume nada.
- El equipo debe estar encendido a esa hora; Close & Go evita que se suspenda.

## Close & Go

Activa el interruptor en el panel (o `close-go on`) y cierra la tapa: la pantalla se apaga, pero la laptop no se suspende y tus agentes siguen trabajando. Mientras está activo, el panel muestra un icono de laptop.

- En Linux bloquea la suspensión con `systemd-inhibit` (o `elogind-inhibit` sin systemd) y ajusta temporalmente el gestor de energía de KDE, XFCE, Cinnamon o MATE para que la tapa solo apague la pantalla.
- Con la tapa cerrada y sin cargador pasa al perfil de ahorro de energía; al abrir la tapa o conectar el cargador vuelve a tu perfil.
- En Windows cambia la acción de la tapa a «No hacer nada» con `powercfg`, mantiene el equipo despierto y apaga la pantalla en cuanto cierras la tapa.
- En macOS usa `pmset disablesleep`. La primera vez pide tu contraseña para crear una regla en `/etc/sudoers.d/luse` que solo permite ese comando; después ya no la pide.
- En todos los sistemas la pantalla se apaga al cerrar la tapa, salvo que tengas un monitor externo conectado: así sigues trabajando en él.
- Al desactivarlo restaura tu configuración. Se apaga solo si la batería baja al 10% sin cargador y no se mantiene tras reiniciar.
- Solo aparece en equipos con tapa. En una computadora de escritorio, la página de información (ⓘ) lo marca como no disponible.

## Avisos al celular

LUSE puede avisarte en el celular con [ntfy](https://ntfy.sh), una app gratuita y de código abierto para Android e iOS que no pide cuenta.

1. Instala ntfy en tu celular.
2. En la pestaña **Avisos** de la configuración activa **Avisos al celular** (o `luse avisos on`). LUSE crea un tema privado al azar, por ejemplo `luse-4ab1dd81c43fa929208e`, y envía un aviso de prueba.
3. Escanea el QR con la cámara del celular: abre el tema en ntfy para suscribirte sin escribirlo. Está en la pestaña **Avisos** (botón **QR**) y en `luse avisos`. También puedes copiar el tema y escribirlo en la app con **+**.

<p align="center"><img src="docs/avisos.png" width="300" alt="Pestaña Avisos: tema de ntfy, umbrales de uso y eventos"></p>

En la misma pestaña eliges los umbrales de uso y de qué eventos quieres enterarte.

| Aviso | Cuándo llega |
|---|---|
| Fresh Start o Close & Go activado | Al encenderlos o apagarlos, con tus horas de inicio |
| Tu fresh de las 06:00 se realizó correctamente | Tras cada inicio; el primero del día incluye el horario de hoy |
| Tu fresh falló | Solo el primer fallo seguido; LUSE reintenta solo |
| Tu uso llegó al 80 %, 95 % o 100 % | Una vez por ventana; los umbrales (75, 80, 90, 95, 100) se eligen en el panel. La semana avisa al 90 y al 100 % |
| Tu refresco está listo | Cuando tu ventana de 5 horas se reinicia y Fresh Start no la va a iniciar |
| Sesión vencida | Cuando Claude o Codex piden iniciar sesión de nuevo |

- Los avisos llevan el nombre del equipo, para distinguir la laptop del servidor.
- Solo se envían porcentajes y horas: nunca tokens, correos ni el contenido de tus conversaciones.
- Quien conozca el tema puede leer los avisos, por eso es largo y aleatorio. Si prefieres tu propio servidor: `luse avisos --servidor https://tu-ntfy --token TU_TOKEN`.
- El aviso de «refresco listo» usa un timer de systemd a la hora exacta del reinicio; sin systemd llega con la siguiente consulta.

## Varias cuentas

Puedes usar LUSE con una sola cuenta o con varias: por ejemplo, tres de Claude y ninguna de Codex. Cada cuenta vive en su propia carpeta (`~/.claude-2`, `~/.codex-2`…), como ya lo admiten las CLI oficiales con `CLAUDE_CONFIG_DIR` y `CODEX_HOME`.

- **Nombre e iniciales automáticos**: cada cuenta se muestra con su correo, y las iniciales salen de él (ana.lopez@… → AN). Aparecen junto al icono cuando tienes más de una del mismo servicio.
- **Menú ⋮**: cada cuenta tiene su menú con Cambiar nombre, Ocultar de la barra, Abrir en terminal, Usar en este equipo y Cerrar sesión y quitar.
- **Abrir en terminal**: abre una terminal nueva con esa cuenta, ya dentro de Claude o Codex, y solo su configuración (`settings.json`, `CLAUDE.md` y skills de su carpeta). Puedes tener varias abiertas a la vez, cada una con una cuenta distinta, incluso en el mismo proyecto.
- **Usar en este equipo**: la vuelve la cuenta predeterminada, la que usan las terminales normales y los editores.
- **Cambiar nombre**: pones el nombre con que se muestra la cuenta («Aleff trabajo» → AT). Útil si tus cuentas se llaman igual. Déjalo vacío para volver al correo.
- **Ordenar**: arrastra la manija ⠿ (o usa ↑ ↓ con ella enfocada) para elegir el orden de las cuentas en la barra, el dashboard y Fresh Start.
- **Mostrar u ocultar en la barra**: quitas una cuenta de la barra sin dejar de consultarla; sigue en el dashboard, en Fresh Start y en los avisos. Si ocultas todas, la barra muestra solo el logo de LUSE.
- **Añadir**: en **Configuración › General › Añadir cuenta** (o `luse cuentas agregar claude`) se abre el inicio de sesión con su QR.
- **Usar**: hace que `claude` o `codex` en tu terminal usen esa cuenta. Cierra Claude Code o Codex antes de cambiar.
- **Cerrar sesión y quitar**: pide confirmación, cierra la sesión con el logout oficial, borra la carpeta que creó LUSE y la quita del panel, del Fresh Start y de los avisos.
- **Fresh Start y avisos** funcionan por cuenta: eliges cuáles se inician y los avisos dicen de cuál hablan («Claude · AE al 90 %»).

```console
$ luse cuentas
Claude       AE   Aleff Espinosa · Max  (principal)
Claude-2     MR   Mario Ruiz · Pro
Claude-3     AT   Ana Torres · Max

$ luse cuentas nombre Claude-2 Aleff trabajo
$ luse cuentas ocultar Claude-3
$ luse cuentas subir Claude-2
```

## Recursos

La parte inferior del panel muestra una tabla con CPU, RAM y GPU del sistema y de LUSE. Solo se mide con el panel abierto, cada 2 segundos; cerrado no consume nada.

| Fuente | KDE | GNOME | Windows | macOS |
|---|---|---|---|---|
| Sistema | Sensores de Plasma | `/proc`, `gpu_busy_percent` (AMD) o `nvidia-smi` | Contadores de rendimiento | CPU y RAM |
| LUSE | Comando `luse`: CPU y GPU medias de la última hora y pico de RAM | Igual que KDE | La app completa, incluido WebView2 | El proceso principal de LUSE, sin la vista web |

En Linux el widget vive dentro del proceso del panel y no se puede medir aparte. En GNOME con gráficos Intel la GPU del sistema aparece como «–».

## Restablecer

Si algo deja de funcionar, abre la información (ⓘ) y pulsa **Restablecer** (pide confirmación). Cierra todas las sesiones de Claude y Codex del equipo (también las carpetas `.claude-N` y `.codex-N` que no estén en la lista), apaga Close & Go y el Fresh Start, quita sus timers, borra la caché y el estado y vuelve a los valores de fábrica, conservando las rutas detectadas de `claude` y `codex`. En Windows y macOS además vuelve a conectar la statusline de Claude Code.

## Terminal

```console
$ luse
Claude 9% · Codex 3%

$ luse -v
Claude 9% · Codex 3%
Claude: sesión 9% (reinicia 14:30) · semana 41%
Codex: sesión 3% (reinicia 15:10) · semana 22%
```

| Comando | Qué hace |
|---|---|
| `luse -v` | Detalle de sesión, semana y reinicios |
| `luse --json` | Datos en JSON |
| `luse --waybar` · `--genmon` | Formato para Waybar o el Monitor genérico de XFCE |
| `luse --forzar` | Vuelve a consultar si el último dato tiene más de 1 minuto |
| `luse fresh-start` | Estado del Fresh Start: cuentas, horario, ventanas, próximo inicio y último ping |
| `luse fresh-start on\|off [--desde 6] [--hasta 18\|todo] [--dias L-V] [--cuentas claude,codex]` | Configura el Fresh Start; los días van como `L M X J V S D`, rangos (`L-V`), listas (`L,X,V`) o `todos` |
| `luse --renovar-estado` · `--renovar-config '<json>'` | Lo mismo en JSON, para paneles y scripts |
| `luse login [claude\|codex\|<cuenta>]` | Inicia sesión desde la terminal con QR, también por SSH y sin navegador |
| `luse terminal <cuenta>` | Abre una terminal nueva con esa cuenta |
| `luse env <cuenta>` | Variables para usar la cuenta en la terminal actual: `eval "$(luse env Claude-2)"` (en Windows, `luse env Claude-2 \| iex`) |
| `luse cuentas` | Lista tus cuentas con sus iniciales y plan |
| `luse cuentas agregar\|usar\|eliminar\|on\|off …` | Añade una cuenta, la hace la predeterminada del equipo, cierra su sesión o la activa y desactiva |
| `luse cuentas nombre\|mostrar\|ocultar\|subir\|bajar <id> …` | Cambia el nombre que se muestra, la muestra u oculta en la barra o la reordena |
| `luse avisos [on\|off\|probar] [--umbrales 80,95,100] [--eventos …] [--servidor URL] [--token X]` | Avisos al celular con ntfy: estado, tema y configuración |
| `luse --recursos` | Consumo de LUSE en la última hora |
| `luse --restablecer` | Vuelve a los valores de fábrica |
| `close-go on` · `off` · `estado` · `soporte` | Activa, desactiva o consulta Close & Go, o revisa si el equipo tiene tapa |

En Windows y macOS están los mismos comandos salvo `--waybar`, `--genmon`, `--recursos` y `close-go`.

## Cómo funciona y privacidad

LUSE lee las credenciales que Claude Code y Codex ya guardan en `~/.claude/.credentials.json` (en macOS, en el Llavero, con la misma herramienta `security` que usa Claude Code) y `~/.codex/auth.json`, y consulta los mismos datos que muestran `/usage` en Claude Code y `/status` en Codex. No renueva tokens, no tiene servidores propios ni telemetría; solo si activas los avisos, manda a ntfy el texto de cada aviso. El Fresh Start, solo si lo activas, envía un «Di ok» a Claude o a Codex con su propia CLI, igual que si lo escribieras tú.

- Para Claude, la fuente principal es la statusline de Claude Code: el instalador añade `luse --statusline` a `~/.claude/settings.json` (encadenando la tuya si ya tenías una) y cada respuesta actualiza el uso sin peticiones extra. La API solo se consulta cuando ese dato tiene más de 10 minutos.
- Las consultas de red se hacen como máximo cada 5 minutos por servicio y se guardan en `~/.cache/luse/uso.json`.
- Si el servicio limita las consultas, LUSE espera lo que indica `Retry-After` (de 1 minuto a 24 horas; sin esa cabecera, de 2 minutos a 1 hora), conserva el último dato y lo atenúa si tiene más de 15 minutos.
- Si la ventana de 5 horas ya se reinició, muestra 0% sin consultar.

Los endpoints consultados no son una API pública documentada y pueden cambiar sin aviso.

El detalle de qué sale de tu equipo, cómo se protege y cómo reportar una vulnerabilidad está en [SECURITY.md](SECURITY.md).

## Desinstalación

- **Linux**: desde el repositorio, `bash install.sh --desinstalar`. Desactiva Close & Go y el Fresh Start y elimina los comandos, los iconos, la caché, los timers y la integración de KDE o GNOME.
- **Windows**: desde «Aplicaciones instaladas». Restaura la statusline y la acción de la tapa, y quita `luse` del PATH.
- **macOS**: `curl -fsSL https://github.com/aleff-eco/luseia/releases/latest/download/macos.sh | sh -s -- --desinstalar`. Restaura la statusline y el reposo, quita el comando `luse`, el inicio automático y la regla de Close & Go (esta última pide tu contraseña).

## Desarrollo

```bash
python3 -m unittest discover -s pruebas      # lógica de Linux
cd windows && cargo test -p luse-core        # lógica de Windows y macOS, con los mismos casos
```

Para compilar el instalador de Windows en local, compila antes el comando de la terminal y cópialo a `windows/app/binaries/luse-cli-<target>.exe`, como hace el CI. En macOS es igual, sin `.exe`, y `npx @tauri-apps/cli build` genera `LUSE.app`.

Los casos de [pruebas/casos-renovar.json](pruebas/casos-renovar.json) se comparten entre Python y Rust para que ambas versiones decidan igual. GitHub Actions ejecuta las pruebas en cada push y pull request y adjunta los instaladores de Windows y macOS como artefactos; al subir una etiqueta `v*` crea un borrador del release con los instaladores, que se publica desde GitHub.

## Novedades de la 1.4.0

- **LUSE llega a macOS** (beta): icono en la barra de menús, multicuentas con el Llavero, Fresh Start, Close & Go, avisos, recursos y el comando `luse`. Se instala con un comando en la Terminal.
- **Windows deja de parecer sospechoso para el antivirus:** ya no crea una tarea programada ni abre PowerShell oculto. El comando de la terminal se instala como `luse.exe` y el PATH se edita sin scripts. Por eso desaparece «Despertar el equipo» del Fresh Start: ahora corre mientras LUSE está abierto.
- **Más estable en los tres sistemas:** las credenciales y la configuración se escriben de forma atómica y conservan sus permisos; si un cambio de cuenta falla a la mitad, se deshace; la app ya no se congela al editar cuentas.
- Cambiar de cuenta detecta mejor si Claude Code o Codex siguen abiertos y ya no confunde Claude Code con la app de escritorio de Claude.

## Novedades de la 1.3.7

- **Abrir en terminal arranca Claude o Codex de una vez** con la cuenta elegida. En Windows abre una consola nueva con la cuenta ya puesta; antes podía fallar al pasar por Windows Terminal.
- **El nombre de cada cuenta es su correo** hasta que le pongas otro; si lo borras, vuelve al correo.
- **LUSE ya no muestra el nombre de otra cuenta:** comprueba que la identidad corresponda a la sesión guardada. Si no coincide, muestra la cuenta sin nombre en vez de uno equivocado.
- En Windows, la cuenta predeterminada guarda su identidad donde la leen Claude Code y LUSE, y con `CLAUDE_CONFIG_DIR` o `CODEX_HOME` definidos se abre la carpeta correcta.
- Si la primera búsqueda de actualizaciones falla (por ejemplo, sin red al encender), LUSE vuelve a intentarlo a los 10 minutos.

## Novedades de la 1.3.6

- **Abrir en terminal:** cada cuenta abre su propia terminal con su configuración, así puedes trabajar con varias cuentas a la vez. En Windows usa Windows Terminal si está instalado y pone el nombre de la cuenta en la pestaña.
- **Usar en este equipo** reemplaza a «Usar en la terminal» y sigue cambiando la cuenta predeterminada.
- Comandos `luse terminal <cuenta>` y `luse env <cuenta>`.

## Novedades de la 1.3.5

- **Actualización automática en Windows:** LUSE busca versiones nuevas cada 6 horas; cuando hay una, aparece un punto azul en Información y se instala con un clic. A partir de esta versión ya no hace falta descargar el instalador a mano.
- **Conexiones más seguras en Windows:** las consultas de uso y los avisos usan TLS con intercambio de claves post-cuántico.
- **Restablecer cierra todas las sesiones:** cierra la sesión de cada cuenta de Claude y Codex del equipo, también las carpetas `.claude-N` y `.codex-N` que no estaban en la lista, para que ninguna cuenta reaparezca después.
- **Eliminar una cuenta borra sus credenciales** aunque falle el cierre de sesión de la CLI.
- El plan de Claude en Windows se muestra como Max o Pro en lugar del nombre interno del nivel.
- Dependencias de Windows al día.

## Novedades de la 1.3.4

- **Muchas cuentas sin desbordarse:** con 5, 10 o más cuentas solo se desplaza la lista; la cabecera, Close & Go, Fresh Start y la barra de recursos quedan fijos, y la ventana nunca pasa del alto de la pantalla.
- **Cuentas de Fresh Start** debajo de su título, en un recuadro que crece con ellas y se desplaza a partir de unas filas, sin encimarse con el texto ni con los días.
- **Registro de errores** en la página de información (ⓘ): fallos, cierres inesperados y errores de Fresh Start con fecha, origen y repeticiones, con **Copiar informe** para reportarlos. Un punto rojo en ⓘ avisa si hay errores nuevos. En la terminal: `luse --errores`.
- **Usar en la terminal** funciona en Windows aunque tengas abierta la app de escritorio de Claude: antes la confundía con Claude Code en ejecución y no dejaba cambiar de cuenta.
- **Iniciar con Windows:** si la bandeja aún no está lista al iniciar sesión, LUSE reintenta en lugar de quedarse sin icono, y los fallos al activarlo quedan en el registro.

## Novedades de la 1.3.3

- **Iniciar con Windows** vuelve a registrarse una sola vez, al activarlo, y LUSE ya no espera al arrancar. Esa espera y reescribir la entrada de inicio en cada arranque hacían que algunos antivirus lo marcaran como sospechoso.

## Novedades de la 1.3.2

- **Reinicios disponibles de Claude y Codex:** cuántos tienes y cuándo vence el más próximo, con un botón **Aplicar** que abre la página oficial para usarlos.
- **Inicio de sesión más claro:** LUSE abre el navegador y además muestra el enlace y los QR, uno debajo del otro, con una explicación de para qué sirve cada uno y de por qué es seguro. El QR de Codex es más pequeño.
- **Iniciar con Windows** vuelve a funcionar: LUSE renueva su entrada de inicio en cada arranque y espera a que Windows termine de cargar.
- **Usar en la terminal** aparece en Windows aunque no tengas una cuenta predeterminada.
- El tema de ntfy se muestra completo y los textos explican cómo suscribirte desde la app.

## Novedades de la 1.3.1

- **Página de información (ⓘ):** versión, qué funciones tienes activas, **Restablecer** y créditos, para dejar más limpias la pantalla principal y la configuración.
- **Close & Go solo en equipos con tapa:** en una computadora de escritorio desaparece de la pantalla principal y la información lo marca como no disponible.
- **Comando `luse` en Windows:** el instalador lo agrega a la terminal, con los mismos comandos que en Linux.
- El **menú ⋮** de las cuentas ahora flota sobre la lista en Windows y GNOME, sin empujar el contenido.

## Novedades de la 1.3.0

- El comando ahora se llama como el proyecto: `luse login`, `luse avisos`, `luse cuentas`… (antes `ai-uso`).
- **Inicio de sesión en servidores sin escribir códigos:** el código de Claude llega al servidor desde el celular por ntfy.
- **QR para suscribirte a los avisos**, en la terminal y en la pestaña Avisos.
- **Bandeja de Windows más clara:** cada cuenta en una pastilla con el color de su servicio, borde de aviso al 80 y 95 % y detalle de sesión, reinicio y semana al pasar el mouse.
- Avisos redactados de forma más clara y sin emojis.
- Nuevo [SECURITY.md](SECURITY.md): qué datos salen de tu equipo, cómo se protegen y cómo reportar vulnerabilidades.

## Novedades de la 1.2.3

- Cuentas con **avatar de iniciales** y un **menú ⋮** estilo Google para cambiar nombre, ocultar, usar en la terminal o cerrar sesión.
- **Arrastra** las cuentas para ordenarlas; también con el teclado.
- Quitar una cuenta pide confirmación en la misma fila.

## Novedades de la 1.2.2

- **Cambia el nombre** con que se muestra cada cuenta; las iniciales salen del nuevo nombre.
- **Ordena** las cuentas y elige cuáles **se muestran en la barra**. Si ocultas todas, queda solo el logo de LUSE.

## Novedades de la 1.2.1

- **Varias cuentas** de Claude y de Codex, con iniciales automáticas junto al icono: añadir, cambiar la cuenta de la terminal y cerrar sesión con un clic.
- `luse login` inicia sesión desde la terminal con un **QR** para entrar desde el celular, también en servidores por SSH.
- Si el botón **Iniciar sesión** no puede abrir la CLI, el panel lo explica (por ejemplo, «Codex no está instalado») y ofrece **Instalar**.
- Windows busca Claude y Codex también en WinGet, Scoop y `Program Files\nodejs`.

## Novedades de la 1.2.0

- **Avisos al celular** con ntfy: Fresh Start, umbrales de uso, refresco listo y sesión vencida.
- Configuración ordenada en tres pestañas: General, Fresh Start y Avisos; cabe completa incluso en pantallas bajas.
- Activa o desactiva Claude o Codex desde **Configuración › General**.
- Fresh Start elige por defecto las cuentas con sesión iniciada: solo Claude, solo Codex o ambas.
- Nuevo icono de Fresh Start: un reloj coronado de flamas.
- La bandeja de Windows estrena el diseño número, que ahora es el predeterminado.
- Nuevo logo de LUSE, ahora también en la cabecera del panel, en el panel sin datos y en el selector de widgets de KDE.
- El auto-inicio pasa a llamarse **Fresh Start** (`luse fresh-start`; `luse auto-inicio` sigue funcionando).
- Si una sesión vence, el panel lo dice («Sesión vencida») y ofrece el botón **Iniciar sesión**.
- Close & Go apaga la pantalla al cerrar la tapa en Windows y GNOME, salvo con monitor externo.
- CI más rápido y dependencias actualizadas.

## Novedades de la 1.1.0

- Fresh Start: arranca las cuotas de Claude y Codex con horario y días.
- Versión para Windows 10 y 11 (beta).
- Configuración en el panel, recursos CPU, RAM y GPU, y botón Restablecer.
- Botón de inicio de sesión para Claude y Codex.
- Instalador de Windows para x64 y ARM64.
- Nuevo nombre: LUSE.

## Créditos y licencia

LUSE se distribuye bajo la [licencia MIT](LICENSE). El logo de LUSE y los iconos de Fresh Start y Close & Go son propios del proyecto, bajo la misma licencia. Los logos de Claude y Codex proceden de [Lobe Icons](https://github.com/lobehub/lobe-icons) ([MIT](iconos/LICENSE)). Los avisos se entregan con [ntfy](https://ntfy.sh), un servicio de terceros que solo se usa si lo activas. Claude es una marca de Anthropic y Codex es una marca de OpenAI; LUSE no está afiliado a ninguna de las dos.
