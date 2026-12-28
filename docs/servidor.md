# Servidor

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

[Volver al README](../README.md)
