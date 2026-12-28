# Configuración, recursos y restablecer

La configuración está en el botón de engranaje del panel, ordenada en tres pestañas: General, Fresh Start y Avisos.

<p align="center"><img src="configuracion.png" width="300" alt="Configuración de LUSE, pestaña General: servicios, apariencia, recursos y restablecer"></p>

## Recursos

La parte inferior del panel muestra una tabla con CPU, RAM y GPU del sistema y de LUSE. Solo se mide con el panel abierto, cada 2 segundos; cerrado no consume nada.

| Fuente | KDE | GNOME | Windows | macOS |
|---|---|---|---|---|
| Sistema | Sensores de Plasma | `/proc`, `gpu_busy_percent` (AMD) o `nvidia-smi` | Contadores de rendimiento | CPU y RAM |
| LUSE | Comando `luse`: CPU y GPU medias de la última hora y pico de RAM | Igual que KDE | La app completa, incluido WebView2 | El proceso principal de LUSE, sin la vista web |

En Linux el widget vive dentro del proceso del panel y no se puede medir aparte. En GNOME con gráficos Intel la GPU del sistema aparece como «–».

## Restablecer

Si algo deja de funcionar, abre la información (ⓘ) y pulsa **Restablecer** (pide confirmación). Cierra todas las sesiones de Claude y Codex del equipo (también las carpetas `.claude-N` y `.codex-N` que no estén en la lista), apaga Close & Go y el Fresh Start, quita sus timers, borra la caché y el estado y vuelve a los valores de fábrica, conservando las rutas detectadas de `claude` y `codex`. En Windows y macOS además vuelve a conectar la statusline de Claude Code.

[Volver al README](../README.md)
