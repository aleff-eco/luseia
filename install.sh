#!/usr/bin/env bash
set -euo pipefail

R="$(cd "$(dirname "$0")" && pwd)"
BIN="$HOME/.local/bin"
DATOS="${XDG_DATA_HOME:-$HOME/.local/share}"
GNOME_EXT="$DATOS/gnome-shell/extensions/ai-uso@aleffeco"
escritorio="${XDG_CURRENT_DESKTOP:-}"

if [ "${1:-}" = "--desinstalar" ]; then
  command -v kpackagetool6 >/dev/null && kpackagetool6 -t Plasma/Applet -r com.aleffeco.aiuso 2>/dev/null || true
  command -v gnome-extensions >/dev/null && gnome-extensions disable ai-uso@aleffeco 2>/dev/null || true
  rm -rf "$BIN/ai-uso" "$DATOS/ai-uso" "$GNOME_EXT" "$HOME/.cache/ai-uso.json"
  echo "Uso IA desinstalado"; exit 0
fi

command -v python3 >/dev/null || { echo "Falta python3" >&2; exit 1; }
mkdir -p "$BIN" "$DATOS/ai-uso/iconos"
install -m 755 "$R/ai-uso" "$BIN/ai-uso"
cp "$R"/iconos/*.svg "$DATOS/ai-uso/iconos/"
echo "Script: $BIN/ai-uso → $("$BIN/ai-uso" || echo 'sin datos todavía')"

case "$escritorio" in
  *KDE*)
    if kpackagetool6 -t Plasma/Applet -l 2>/dev/null | grep -q com.aleffeco.aiuso; then
      kpackagetool6 -t Plasma/Applet -u "$R/kde" >/dev/null
    else
      kpackagetool6 -t Plasma/Applet -i "$R/kde" >/dev/null
    fi
    echo "KDE: clic derecho en el panel → Añadir widgets → «Luseia»" ;;
  *GNOME*|*Unity*)
    rm -rf "$GNOME_EXT"; mkdir -p "$GNOME_EXT"
    cp -r "$R"/gnome/* "$GNOME_EXT/"
    gnome-extensions enable ai-uso@aleffeco 2>/dev/null || true
    echo "GNOME: cierra sesión y vuelve a entrar; luego: gnome-extensions enable ai-uso@aleffeco" ;;
  *)
    echo "Escritorio «${escritorio:-desconocido}»: configura tu panel con $R/otros/README.md" ;;
esac
