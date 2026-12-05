#!/usr/bin/env bash
set -euo pipefail

R="$(cd "$(dirname "$0")" && pwd)"
BIN="$HOME/.local/bin"
DATOS="${XDG_DATA_HOME:-$HOME/.local/share}"
GNOME_EXT="$DATOS/gnome-shell/extensions/ai-uso@aleffeco"
escritorio="${XDG_CURRENT_DESKTOP:-}"
idioma="${LANGUAGE:-${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}}"
t() { if [[ "$idioma" == es* ]]; then echo "$1"; else echo "$2"; fi; }
statusline() {
  python3 - "$1" "$BIN/ai-uso" "$DATOS/ai-uso/statusline.json" <<'PY'
import json, os, shlex, sys
accion, ai_uso, respaldo = sys.argv[1:]
ruta = os.path.realpath(os.path.join(os.environ.get("CLAUDE_CONFIG_DIR") or os.path.expanduser("~/.claude"), "settings.json"))
try:
    cfg = json.load(open(ruta))
except FileNotFoundError:
    cfg = {}
except ValueError:
    sys.exit(f"{ruta}: JSON inválido, statusline sin cambios")
actual = cfg.get("statusLine")
nuestro = isinstance(actual, dict) and actual.get("command", "").startswith(f"{shlex.quote(ai_uso)} --statusline")
if accion == "on" and not nuestro:
    json.dump({"statusLine": actual}, open(respaldo, "w"))
    cmd = f"{shlex.quote(ai_uso)} --statusline"
    if isinstance(actual, dict) and actual.get("command"):
        cmd += " -- " + shlex.quote(actual["command"])
    cfg["statusLine"] = {**(actual or {}), "type": "command", "command": cmd}
elif accion == "off" and nuestro:
    try:
        anterior = json.load(open(respaldo)).get("statusLine")
    except (OSError, ValueError):
        anterior = None
    if anterior:
        cfg["statusLine"] = anterior
    else:
        cfg.pop("statusLine", None)
else:
    sys.exit()
os.makedirs(os.path.dirname(ruta), exist_ok=True)
tmp = ruta + ".tmp"
with open(tmp, "w") as f:
    json.dump(cfg, f, indent=2, ensure_ascii=False)
if os.path.exists(ruta):
    os.chmod(tmp, os.stat(ruta).st_mode & 0o7777)
os.replace(tmp, ruta)
PY
}

CFG="${XDG_CONFIG_HOME:-$HOME/.config}"
if [ -d "$CFG/luseia" ] && [ ! -e "$CFG/luse" ]; then mv "$CFG/luseia" "$CFG/luse"; fi
rm -rf "$HOME/.cache/luseia"

gnome_clasica() {
  python3 - "$1" <<'PY'
import json, re, sys
ruta = sys.argv[1]
js = open(f"{ruta}/extension.js").read()
js = re.sub(r"^import (\w+) from 'cairo';$", r"const \1 = imports.cairo;", js, flags=re.M)
js = re.sub(r"^import (\w+) from 'gi://(\w+)';$", r"const \1 = imports.gi.\2;", js, flags=re.M)
js = re.sub(r"^import \* as (\w+) from 'resource:///org/gnome/shell/ui/(\w+)\.js';$", r"const \1 = imports.ui.\2;", js, flags=re.M)
js = re.sub(r"^import \{Extension\} from .*$\n", "", js, flags=re.M)
js = js.replace("export default class AiUsoExtension extends Extension {",
                "class AiUsoExtension {\n    constructor(meta) {\n        this.uuid = meta.uuid;\n    }\n")
js += "\nfunction init(meta) {\n    return new AiUsoExtension(meta);\n}\n"
if re.search(r"^(import|export) ", js, flags=re.M):
    sys.exit("extension.js: conversión incompleta para GNOME 42-44")
open(f"{ruta}/extension.js", "w").write(js)
meta = json.load(open(f"{ruta}/metadata.json"))
meta["shell-version"] = ["42", "43", "44"]
json.dump(meta, open(f"{ruta}/metadata.json", "w"), indent=2, ensure_ascii=False)
PY
}

servidor() {
  if command -v loginctl >/dev/null && command -v systemctl >/dev/null; then
    if loginctl enable-linger "$(id -un)" 2>/dev/null; then
      t "Servidor: el Fresh Start seguirá funcionando sin sesión abierta (linger activado)." \
        "Server: Fresh Start keeps running without a login session (linger enabled)."
    else
      t "Servidor: para que el Fresh Start funcione sin sesión abierta, ejecuta: sudo loginctl enable-linger $(id -un)" \
        "Server: to keep Fresh Start running without a login session, run: sudo loginctl enable-linger $(id -un)"
    fi
  fi
  t "Uso: ai-uso -v · Fresh Start: ai-uso fresh-start on --desde 6 --dias L-V" \
    "Usage: ai-uso -v · Fresh Start: ai-uso fresh-start on --desde 6 --dias 0-4"
}

if [ "${1:-}" = "--desinstalar" ]; then
  [ -x "$BIN/close-go" ] && "$BIN/close-go" off >/dev/null || true
  [ -x "$BIN/ai-uso" ] && "$BIN/ai-uso" --renovar-config '{"activo": false}' >/dev/null || true
  [ -x "$BIN/ai-uso" ] && "$BIN/ai-uso" --avisos-config '{"activo": false}' >/dev/null || true
  rm -f "${XDG_CONFIG_HOME:-$HOME/.config}"/systemd/user/luse-renovar.{service,timer} \
    "${XDG_CONFIG_HOME:-$HOME/.config}"/luse/{renovar,avisos,servicios}.json "$DATOS/icons/hicolor/scalable/apps/luse.svg"
  systemctl --user daemon-reload 2>/dev/null || true
  statusline off || true
  command -v kpackagetool6 >/dev/null && kpackagetool6 -t Plasma/Applet -r com.aleffeco.aiuso 2>/dev/null || true
  command -v gnome-extensions >/dev/null && gnome-extensions disable ai-uso@aleffeco 2>/dev/null || true
  rm -rf "$BIN/ai-uso" "$BIN/close-go" "$DATOS/ai-uso" "$GNOME_EXT" "$HOME"/.cache/ai-uso* "$HOME/.cache/luse"
  t "LUSE desinstalado" "LUSE uninstalled"; exit 0
fi

command -v python3 >/dev/null || { t "Falta python3" "python3 is required" >&2; exit 1; }
mkdir -p "$BIN" "$DATOS/ai-uso/iconos"
install -m 755 "$R/ai-uso" "$BIN/ai-uso"
install -m 755 "$R/close-go" "$BIN/close-go"
cp "$R"/iconos/*.svg "$DATOS/ai-uso/iconos/"
install -Dm 644 "$R/iconos/luse.svg" "$DATOS/icons/hicolor/scalable/apps/luse.svg"
statusline on || true
"$BIN/ai-uso" --renovar-config '{}' >/dev/null || true
echo "ai-uso → $("$BIN/ai-uso" || echo –)"

case "$escritorio" in
  *KDE*)
    if kpackagetool6 -t Plasma/Applet -l 2>/dev/null | grep -q com.aleffeco.aiuso; then
      kpackagetool6 -t Plasma/Applet -u "$R/kde" >/dev/null
    else
      kpackagetool6 -t Plasma/Applet -i "$R/kde" >/dev/null
    fi
    t "KDE: clic derecho en el panel → Añadir widgets → «LUSE»" "KDE: right-click the panel → Add Widgets → \"LUSE\"" ;;
  *GNOME*|*Unity*)
    rm -rf "$GNOME_EXT"; mkdir -p "$GNOME_EXT"
    cp -r "$R"/gnome/* "$GNOME_EXT/"
    version="$(gnome-shell --version 2>/dev/null | grep -oE '[0-9]+' | head -1)"
    if [ -n "$version" ] && [ "$version" -lt 45 ]; then gnome_clasica "$GNOME_EXT"; fi
    gnome-extensions enable ai-uso@aleffeco 2>/dev/null || true
    t "GNOME: cierra sesión y vuelve a entrar; luego: gnome-extensions enable ai-uso@aleffeco" "GNOME: log out and back in, then: gnome-extensions enable ai-uso@aleffeco" ;;
  *)
    if [ -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ] && [ "${1:-}" != "--servidor" ]; then
      t "Configura tu panel con $R/otros/README.md" "Set up your panel with $R/otros/README.md"
    else
      servidor
    fi ;;
esac
