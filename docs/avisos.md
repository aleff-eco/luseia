# Avisos al celular

LUSE puede avisarte en el celular con [ntfy](https://ntfy.sh), una app gratuita y de código abierto para Android e iOS que no pide cuenta.

1. Instala ntfy en tu celular.
2. En la pestaña **Avisos** de la configuración activa **Avisos al celular** (o `luse avisos on`). LUSE crea un tema privado al azar, por ejemplo `luse-4ab1dd81c43fa929208e`, y envía un aviso de prueba.
3. Escanea el QR con la cámara del celular: abre el tema en ntfy para suscribirte sin escribirlo. Está en la pestaña **Avisos** (botón **QR**) y en `luse avisos`. También puedes copiar el tema y escribirlo en la app con **+**.

<p align="center"><img src="avisos.png" width="300" alt="Pestaña Avisos: tema de ntfy, umbrales de uso y eventos"></p>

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

[Volver al README](../README.md)
