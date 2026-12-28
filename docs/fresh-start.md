# Fresh Start

La ventana de 5 horas empieza con tu primer mensaje. Si empiezas a trabajar a las 8 pero LUSE la abre a las 6, se reinicia a las 11 en vez de a las 13, y sigue encadenando ventanas (11:00, 16:00…) mientras estés dentro del horario.

Configúralo en la pestaña **Fresh Start** del engranaje:

<p align="center"><img src="fresh-start.png" width="300" alt="Pestaña Fresh Start: cuentas, horario, días y ventanas"></p>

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

[Volver al README](../README.md)
