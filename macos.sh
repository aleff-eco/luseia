#!/bin/sh
set -eu

REPO="aleff-eco/luseia"
APP="$HOME/Applications/LUSE.app"
BIN="$HOME/.local/bin"
AGENTE="$HOME/Library/LaunchAgents/LUSE.plist"

if defaults read -g AppleLanguages 2>/dev/null | sed -n 2p | grep -Eq '^[[:space:]]*"?es'; then es=1; else es=; fi
t() { if [ -n "$es" ]; then printf '%s\n' "$1"; else printf '%s\n' "$2"; fi; }

if [ "$(uname -s)" != "Darwin" ]; then
  t "Este instalador es para macOS. En Linux usa install.sh." "This installer is for macOS. On Linux use install.sh." >&2
  exit 1
fi

cerrar() {
  pkill -f "$APP/Contents/MacOS/" 2>/dev/null || true
}

if [ "${1:-}" = "--desinstalar" ] || [ "${1:-}" = "--uninstall" ]; then
  if [ -x "$APP/Contents/MacOS/luse-cli" ]; then "$APP/Contents/MacOS/luse-cli" --desinstalar || true; fi
  cerrar
  if [ -f "$AGENTE" ]; then
    launchctl bootout "gui/$(id -u)" "$AGENTE" 2>/dev/null || true
    rm -f "$AGENTE"
  fi
  rm -rf "$APP"
  if [ -f /etc/sudoers.d/luse ]; then
    t "Quitando el permiso de Close & Go (pide tu contraseña)…" "Removing the Close & Go permission (asks for your password)…"
    sudo rm -f /etc/sudoers.d/luse
  fi
  t "LUSE se desinstaló." "LUSE was uninstalled."
  exit 0
fi

case "$(uname -m)" in
  arm64) ARCH=aarch64 ;;
  x86_64) ARCH=x64 ;;
  *) t "Arquitectura no compatible: $(uname -m)" "Unsupported architecture: $(uname -m)" >&2; exit 1 ;;
esac

URL="https://github.com/$REPO/releases/latest/download/LUSE_$ARCH.app.tar.gz"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

t "Descargando LUSE…" "Downloading LUSE…"
curl -fL --progress-bar "$URL" -o "$TMP/LUSE_$ARCH.app.tar.gz"
curl -fsSL "$URL.sha256" -o "$TMP/LUSE_$ARCH.app.tar.gz.sha256"
(cd "$TMP" && shasum -a 256 -c "LUSE_$ARCH.app.tar.gz.sha256" >/dev/null) || {
  t "La descarga no coincide con su SHA256. Inténtalo de nuevo." "The download does not match its SHA256. Try again." >&2
  exit 1
}
tar -xzf "$TMP/LUSE_$ARCH.app.tar.gz" -C "$TMP"

cerrar
mkdir -p "$(dirname "$APP")"
rm -rf "$APP"
mv "$TMP/LUSE.app" "$APP"
xattr -dr com.apple.quarantine "$APP" 2>/dev/null || true

"$APP/Contents/MacOS/luse-cli" --instalar-cli || t "No se pudo crear el comando luse." "Could not create the luse command."
case ":$PATH:" in
  *":$BIN:"*) ;;
  *)
    perfil="$HOME/.zprofile"
    case "${SHELL:-}" in */bash) perfil="$HOME/.bash_profile" ;; esac
    if ! grep -qsF 'export PATH="$HOME/.local/bin:$PATH"' "$perfil"; then
      printf '\nexport PATH="$HOME/.local/bin:$PATH"\n' >> "$perfil"
    fi
    t "Abre una terminal nueva para usar el comando luse." "Open a new terminal to use the luse command."
    ;;
esac

open "$APP"
t "LUSE quedó instalado en $APP y aparece en la barra de menús." "LUSE is installed in $APP and shows up in the menu bar."
