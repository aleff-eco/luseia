#!/usr/bin/env bash
set -euo pipefail

R="$(cd "$(dirname "$0")" && pwd)"
BIN="$HOME/.local/bin"
DATOS="${XDG_DATA_HOME:-$HOME/.local/share}"
GNOME_EXT="$DATOS/gnome-shell/extensions/ai-uso@aleffeco"
escritorio="${XDG_CURRENT_DESKTOP:-}"
idioma="${LANGUAGE:-${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}}"
t() { if [[ "$idioma" == es* ]]; then echo "$1"; else echo "$2"; fi; }

if [ "${1:-}" = "--desinstalar" ]; then
  [ -x "$BIN/close-go" ] && "$BIN/close-go" off >/dev/null || true
  command -v kpackagetool6 >/dev/null && kpackagetool6 -t Plasma/Applet -r com.aleffeco.aiuso 2>/dev/null || true
  command -v gnome-extensions >/dev/null && gnome-extensions disable ai-uso@aleffeco 2>/dev/null || true
  rm -rf "$BIN/ai-uso" "$BIN/close-go" "$DATOS/ai-uso" "$GNOME_EXT" "$HOME/.cache/ai-uso.json"
  t "Luseia desinstalado" "Luseia uninstalled"; exit 0
fi

command -v python3 >/dev/null || { t "Falta python3" "python3 is required" >&2; exit 1; }
mkdir -p "$BIN" "$DATOS/ai-uso/iconos"
install -m 755 "$R/ai-uso" "$BIN/ai-uso"
install -m 755 "$R/close-go" "$BIN/close-go"
cp "$R"/iconos/*.svg "$DATOS/ai-uso/iconos/"
echo "ai-uso → $("$BIN/ai-uso" || echo –)"

case "$escritorio" in
  *KDE*)
    if kpackagetool6 -t Plasma/Applet -l 2>/dev/null | grep -q com.aleffeco.aiuso; then
      kpackagetool6 -t Plasma/Applet -u "$R/kde" >/dev/null
    else
      kpackagetool6 -t Plasma/Applet -i "$R/kde" >/dev/null
    fi
    t "KDE: clic derecho en el panel → Añadir widgets → «Luseia»" "KDE: right-click the panel → Add Widgets → \"Luseia\"" ;;
  *GNOME*|*Unity*)
    rm -rf "$GNOME_EXT"; mkdir -p "$GNOME_EXT"
    cp -r "$R"/gnome/* "$GNOME_EXT/"
    gnome-extensions enable ai-uso@aleffeco 2>/dev/null || true
    t "GNOME: cierra sesión y vuelve a entrar; luego: gnome-extensions enable ai-uso@aleffeco" "GNOME: log out and back in, then: gnome-extensions enable ai-uso@aleffeco" ;;
  *)
    t "Configura tu panel con $R/otros/README.md" "Set up your panel with $R/otros/README.md" ;;
esac
