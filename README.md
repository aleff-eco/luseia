<p align="center"><a href="https://luse.devaleff.com/"><img src="docs/banner.png" alt="LUSE, con un reloj de paletas que marca las 06:00"></a></p>

<h1 align="center">LUSE</h1>

<p align="center">
  <b>Tus agentes, listos cuando tú lo estés.</b><br>
  Tu uso de Claude Code y Codex en el panel de Linux, la bandeja de Windows o la barra de menús de macOS.
</p>

<p align="center">
  <a href="https://github.com/aleff-eco/luseia/releases/latest"><img alt="Última versión" src="https://img.shields.io/github/v/release/aleff-eco/luseia?label=%C3%BAltima%20versi%C3%B3n&color=e0533a"></a>
  <a href="https://github.com/aleff-eco/luseia/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/aleff-eco/luseia/actions/workflows/ci.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="Licencia MIT" src="https://img.shields.io/badge/licencia-MIT-221d1a"></a>
</p>

<p align="center">
  <a href="https://luse.devaleff.com/">Sitio web</a> ·
  <a href="#instalación">Instalación</a> ·
  <a href="#terminal">Terminal</a> ·
  <a href="#documentación">Documentación</a> ·
  <a href="https://luse.devaleff.com/en/">English</a>
</p>

## Instalación

**Linux**, con Python 3.8 o posterior. En un servidor sin escritorio lo detecta solo.

```bash
git clone https://github.com/aleff-eco/luseia.git && bash luseia/install.sh
```

**macOS 11 o posterior** (beta), Apple Silicon o Intel.

```bash
curl -fsSL https://github.com/aleff-eco/luseia/releases/latest/download/macos.sh | sh
```

**Windows 10 y 11** (beta): descarga el instalador `x64` o `arm64` de la [última versión](https://github.com/aleff-eco/luseia/releases/latest).

Necesitas la CLI de `claude`, la de `codex` o ambas. Si falta iniciar sesión, el panel te ofrece el botón. Los pasos de cada sistema están en [docs/instalacion.md](docs/instalacion.md).

## Características

<img src="docs/panel.png" width="280" align="right" alt="Panel de LUSE con el uso de Claude y Codex, Close &amp; Go, Fresh Start y recursos">

- **Uso a la vista**: sesión de 5 horas, semana y cuenta regresiva hasta cada reinicio. Naranja desde 80% y rojo desde 95%.
- **[Fresh Start](docs/fresh-start.md)**: abre tu ventana de 5 horas a la hora que elijas para que se reinicie antes.
- **[Close & Go](docs/close-and-go.md)**: cierra la tapa; la pantalla se apaga y tus agentes siguen trabajando.
- **[Avisos al celular](docs/avisos.md)** con [ntfy](https://ntfy.sh): Fresh Start, los umbrales de uso que elijas, refresco listo y sesión vencida.
- **[Varias cuentas](docs/cuentas.md)** de Claude y de Codex, cada una con su nombre, sus iniciales y su propia terminal.
- **[Servidores](docs/servidor.md)**: todo por SSH, con inicio de sesión por QR y sin abrir puertos.
- **Inicio de sesión en un clic**: si una sesión falta o se venció, el panel lo dice y abre el inicio oficial.
- **Reinicios disponibles**: cuántos tienes en Claude y Codex, y cuándo vence el más próximo.
- **[Recursos](docs/panel.md#recursos)**: CPU, RAM y GPU del sistema y de LUSE, solo con el panel abierto.
- **A tu manera**: número o círculo con el logo, y porcentaje usado o libre.
- **Ligero**: sin dependencias externas de Python, con caché y respeto de los límites de consulta.
- **En español o inglés**, según el idioma del sistema.

<br clear="right">

## Fresh Start

<p align="center"><img src="docs/ventanas.png" alt="Sin LUSE, si empiezas a las 8 la ventana se reinicia a las 13. Con LUSE se abre a las 6 y se reinicia a las 11, 16 y 21."></p>

La ventana empieza con tu primer mensaje. Si empiezas a las 8:00 pero LUSE la abrió a las 6:00, se reinicia a las 11:00 y no a las 13:00. Envía el mensaje más pequeño posible con la CLI oficial, y nunca si ya hay una ventana activa.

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

Funciona con o sin systemd. Distribuciones habituales y otros paneles: [docs/instalacion.md](docs/instalacion.md#distribuciones-y-sistemas-de-inicio) y [otros/README.md](otros/README.md).

## Terminal

```console
$ luse -v
Claude 9% · Codex 3%
Claude: sesión 9% (reinicia 14:30) · semana 41%
Codex: sesión 3% (reinicia 15:10) · semana 22%
```

| Comando | Qué hace |
|---|---|
| `luse login` | Inicia sesión con QR, también por SSH |
| `luse cuentas` | Lista y administra tus cuentas |
| `luse terminal <cuenta>` | Abre una terminal nueva con esa cuenta |
| `luse fresh-start on --desde 6 --dias L-V` | Programa tus ventanas |
| `luse avisos on` | Activa los avisos al celular |
| `luse --json` | Datos en JSON para tus scripts |
| `close-go on` | Mantiene la laptop despierta con la tapa cerrada (en Linux) |

Todos los comandos y opciones están en [docs/terminal.md](docs/terminal.md).

## Privacidad

LUSE lee las credenciales que Claude Code y Codex ya guardan en tu equipo y consulta los mismos datos que `/usage` y `/status`. No renueva tokens, no tiene servidores propios ni telemetría, y los avisos, Fresh Start y Close & Go vienen apagados. Los endpoints consultados no son una API pública documentada y pueden cambiar sin aviso.

Qué sale de tu equipo y cómo se protege: [SECURITY.md](SECURITY.md). Cómo y cada cuánto consulta: [docs/como-funciona.md](docs/como-funciona.md).

## Documentación

| Guía | Contenido |
|---|---|
| [Instalación](docs/instalacion.md) | Pasos por sistema, requisitos, actualización y desinstalación |
| [Servidor](docs/servidor.md) | Instalación por SSH e inicio de sesión con QR |
| [Fresh Start](docs/fresh-start.md) | Horarios, días, reintentos y cómo se programa |
| [Close & Go](docs/close-and-go.md) | Qué cambia en cada sistema y cómo se restaura |
| [Avisos al celular](docs/avisos.md) | ntfy, umbrales, eventos y servidor propio |
| [Varias cuentas](docs/cuentas.md) | Añadir, nombrar, ordenar, ocultar y usar cuentas |
| [Panel](docs/panel.md) | Configuración, recursos y restablecer |
| [Terminal](docs/terminal.md) | Todos los comandos, opciones y formatos para paneles |
| [Cómo funciona](docs/como-funciona.md) | De dónde salen los datos y cada cuánto se consultan |
| [Desarrollo](docs/desarrollo.md) | Pruebas, compilación y publicación |
| [Novedades](CHANGELOG.md) | Cambios de cada versión |

## Desinstalación

- **Linux**: desde el repositorio, `bash install.sh --desinstalar`.
- **Windows**: desde «Aplicaciones instaladas».
- **macOS**: `curl -fsSL https://github.com/aleff-eco/luseia/releases/latest/download/macos.sh | sh -s -- --desinstalar`.

Qué quita y qué restaura en cada sistema: [docs/instalacion.md](docs/instalacion.md#desinstalación).

## Créditos y licencia

Creado por [Aleff Espinosa Cordova](https://www.devaleff.com/). LUSE se distribuye bajo la [licencia MIT](LICENSE). El logo de LUSE y los iconos de Fresh Start y Close & Go son propios del proyecto, bajo la misma licencia. Los logos de Claude y Codex proceden de [Lobe Icons](https://github.com/lobehub/lobe-icons) ([MIT](iconos/LICENSE)). Los avisos se entregan con [ntfy](https://ntfy.sh), un servicio de terceros que solo se usa si lo activas. Claude es una marca de Anthropic y Codex es una marca de OpenAI; LUSE no está afiliado a ninguna de las dos.
