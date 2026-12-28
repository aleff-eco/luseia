# Cómo funciona

LUSE lee las credenciales que Claude Code y Codex ya guardan en `~/.claude/.credentials.json` (en macOS, en el Llavero, con la misma herramienta `security` que usa Claude Code) y `~/.codex/auth.json`, y consulta los mismos datos que muestran `/usage` en Claude Code y `/status` en Codex. No renueva tokens, no tiene servidores propios ni telemetría; solo si activas los avisos, manda a ntfy el texto de cada aviso. El Fresh Start, solo si lo activas, envía un «Di ok» a Claude o a Codex con su propia CLI, igual que si lo escribieras tú.

- Para Claude, la fuente principal es la statusline de Claude Code: el instalador añade `luse --statusline` a `~/.claude/settings.json` (encadenando la tuya si ya tenías una) y cada respuesta actualiza el uso sin peticiones extra. La API solo se consulta cuando ese dato tiene más de 10 minutos.
- Las consultas de red se hacen como máximo cada 5 minutos por servicio y se guardan en `~/.cache/luse/uso.json`.
- Si el servicio limita las consultas, LUSE espera lo que indica `Retry-After` (de 1 minuto a 24 horas; sin esa cabecera, de 2 minutos a 1 hora), conserva el último dato y lo atenúa si tiene más de 15 minutos.
- Si la ventana de 5 horas ya se reinició, muestra 0% sin consultar.

Los endpoints consultados no son una API pública documentada y pueden cambiar sin aviso.

El detalle de qué sale de tu equipo, cómo se protege y cómo reportar una vulnerabilidad está en [SECURITY.md](../SECURITY.md).

[Volver al README](../README.md)
