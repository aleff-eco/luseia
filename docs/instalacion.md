# Instalación

## Linux

```bash
git clone https://github.com/aleff-eco/luseia.git && bash luseia/install.sh
```

- **KDE Plasma**: clic derecho en el panel → «Añadir widgets» → «LUSE».
- **GNOME**: cierra sesión y vuelve a entrar. Si no aparece, ejecuta `gnome-extensions enable luse@aleffeco`.

Requisitos: Python 3.8 o posterior (probado en el CI con 3.8 y la última versión) y la CLI de `claude`, de `codex` o de ambas. systemd es opcional. Si una no tiene sesión, el panel ofrece el botón **Iniciar sesión**, que abre `claude auth login` o `codex login` en una terminal.

Para actualizar, ejecuta `git pull` en el repositorio y vuelve a lanzar `bash install.sh`.

Para un servidor sin escritorio, consulta [Servidor](servidor.md).

## Windows

Descarga el instalador de la [última versión](https://github.com/aleff-eco/luseia/releases/latest) (`x64` para la mayoría de equipos, `arm64` para equipos con procesador ARM) y ejecútalo; no pide permisos de administrador. LUSE aparece en la bandeja con el porcentaje de cada IA con sesión iniciada, en una pastilla con su color (naranja para Claude, blanca o negra para Codex según la barra) que se bordea de ámbar al 80 % y de rojo al 95 % (o un anillo con el logo, si lo prefieres). Al pasar el mouse ves la sesión, la hora de reinicio y la semana; arranca con Windows y conecta la statusline de Claude Code.

El instalador también agrega el comando `luse` a la terminal (PowerShell o CMD): `luse`, `luse -v`, `luse login`, `luse cuentas`, `luse fresh-start` y `luse avisos` funcionan igual que en Linux. Abre una terminal nueva después de instalar para que lo encuentre.

## macOS

En la Terminal:

```bash
curl -fsSL https://github.com/aleff-eco/luseia/releases/latest/download/macos.sh | sh
```

Descarga la versión para tu Mac (Apple Silicon o Intel), comprueba su SHA256, la instala en `~/Applications/LUSE.app` y la abre; no pide permisos de administrador. LUSE no tiene firma de Apple, por eso se instala desde la terminal: así macOS no la bloquea como haría con una descarga desde el navegador. Aparece en la barra de menús, se abre al iniciar sesión, conecta la statusline de Claude Code y agrega el comando `luse` en `~/.local/bin`. Para actualizar, LUSE avisa en el panel o vuelve a ejecutar el mismo comando.

## Distribuciones y sistemas de inicio

Funciona con o sin systemd (Alpine, Void, Gentoo con OpenRC, Devuan…) y también en servidores sin escritorio; consulta [Servidor](servidor.md).

Distros habituales: Ubuntu 22.04+, Kubuntu 25.04+, Fedora, Debian 12+ (GNOME), KDE neon, Linux Mint, Xubuntu y Arch Linux. Para Cinnamon, MATE, XFCE, Waybar, Polybar e i3 consulta [otros/README.md](../otros/README.md).

## Desinstalación

- **Linux**: desde el repositorio, `bash install.sh --desinstalar`. Desactiva Close & Go y el Fresh Start y elimina los comandos, los iconos, la caché, los timers y la integración de KDE o GNOME.
- **Windows**: desde «Aplicaciones instaladas». Restaura la statusline y la acción de la tapa, y quita `luse` del PATH.
- **macOS**: `curl -fsSL https://github.com/aleff-eco/luseia/releases/latest/download/macos.sh | sh -s -- --desinstalar`. Restaura la statusline y el reposo, quita el comando `luse`, el inicio automático y la regla de Close & Go (esta última pide tu contraseña).

[Volver al README](../README.md)
