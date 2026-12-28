# Terminal

```console
$ luse
Claude 9% · Codex 3%

$ luse -v
Claude 9% · Codex 3%
Claude: sesión 9% (reinicia 14:30) · semana 41%
Codex: sesión 3% (reinicia 15:10) · semana 22%
```

| Comando | Qué hace |
|---|---|
| `luse -v` | Detalle de sesión, semana y reinicios |
| `luse --json` | Datos en JSON |
| `luse --waybar` · `--genmon` | Formato para Waybar o el Monitor genérico de XFCE |
| `luse --forzar` | Vuelve a consultar si el último dato tiene más de 1 minuto |
| `luse fresh-start` | Estado del Fresh Start: cuentas, horario, ventanas, próximo inicio y último ping |
| `luse fresh-start on\|off [--desde 6] [--hasta 18\|todo] [--dias L-V] [--cuentas claude,codex]` | Configura el Fresh Start; los días van como `L M X J V S D`, rangos (`L-V`), listas (`L,X,V`) o `todos` |
| `luse --renovar-estado` · `--renovar-config '<json>'` | Lo mismo en JSON, para paneles y scripts |
| `luse login [claude\|codex\|<cuenta>]` | Inicia sesión desde la terminal con QR, también por SSH y sin navegador |
| `luse terminal <cuenta>` | Abre una terminal nueva con esa cuenta |
| `luse env <cuenta>` | Variables para usar la cuenta en la terminal actual: `eval "$(luse env Claude-2)"` (en Windows, `luse env Claude-2 \| iex`) |
| `luse cuentas` | Lista tus cuentas con sus iniciales y plan |
| `luse cuentas agregar\|usar\|eliminar\|on\|off …` | Añade una cuenta, la hace la predeterminada del equipo, cierra su sesión o la activa y desactiva |
| `luse cuentas nombre\|mostrar\|ocultar\|subir\|bajar <id> …` | Cambia el nombre que se muestra, la muestra u oculta en la barra o la reordena |
| `luse avisos [on\|off\|probar] [--umbrales 80,95,100] [--eventos …] [--servidor URL] [--token X]` | Avisos al celular con ntfy: estado, tema y configuración |
| `luse --recursos` | Consumo de LUSE en la última hora |
| `luse --restablecer` | Vuelve a los valores de fábrica |
| `close-go on` · `off` · `estado` · `soporte` | Activa, desactiva o consulta Close & Go, o revisa si el equipo tiene tapa |

En Windows y macOS están los mismos comandos salvo `--waybar`, `--genmon`, `--recursos` y `close-go`.

[Volver al README](../README.md)
