# Seguridad y privacidad

LUSE vive en tu equipo. No tiene servidores propios, no pide cuenta, no recoge telemetría ni analíticas y no vende ni comparte datos. Este documento explica qué datos toca, adónde van, cómo los protege y cómo lo comprobamos.

## Reportar una vulnerabilidad

Repórtala en privado desde la pestaña [Security › Report a vulnerability](https://github.com/aleff-eco/luseia/security/advisories/new) del repositorio. No abras un issue público.

Incluye la versión, el sistema y los pasos para reproducirla. Confirmamos la recepción, acordamos contigo un plazo para la corrección y te damos crédito en las notas de la versión, salvo que prefieras no aparecer.

Solo la última versión publicada recibe correcciones de seguridad.

## Nuestro compromiso con tus datos

- **Tus credenciales no salen de tu equipo** salvo hacia el propio proveedor (Anthropic u OpenAI), igual que cuando usas Claude Code o Codex.
- **LUSE no tiene servidores.** Nada pasa por infraestructura del proyecto.
- **Sin telemetría ni analíticas.** LUSE no informa de su uso a nadie.
- **Todo lo opcional viene apagado:** avisos, Fresh Start y Close & Go solo funcionan si los activas.
- **Puedes borrarlo todo:** **Restablecer** vuelve a los valores de fábrica y el [desinstalador de cada sistema](README.md#desinstalación) quita LUSE y sus integraciones.

## Qué sale de tu equipo

| Destino | Cuándo | Qué se envía |
|---|---|---|
| `api.anthropic.com` | Al consultar el uso de Claude, como máximo cada 5 minutos | Tu token de Claude Code, igual que `/usage` |
| `chatgpt.com` | Al consultar el uso de Codex, como máximo cada 5 minutos | Tu token de Codex, igual que `/status` |
| CLI oficial de Claude o Codex | Solo con el Fresh Start activo | Un «Di ok», como si lo escribieras tú |
| ntfy (`ntfy.sh` o tu servidor) | Solo con los avisos activos | Título y texto de cada aviso y el nombre del equipo |
| ntfy (`ntfy.sh` o tu servidor) | Solo durante `luse login` de Claude, si envías el código desde el celular | El código de un solo uso que tú envías desde el celular |
| `github.com` | En Windows y macOS, cada 6 horas para buscar versiones nuevas, y al actualizar | Nada tuyo: solo descarga la información de la versión o el instalador |
| `claude.ai` o npm | Solo si pulsas **Instalar** | La descarga del instalador oficial de la CLI |

Para Claude, LUSE usa primero los datos que Claude Code le pasa por la statusline y solo consulta la API si tienen más de 10 minutos; los reinicios disponibles se revisan como máximo una vez por hora.

## Medidas integradas

**Credenciales**

- LUSE lee las credenciales que Claude Code y Codex ya guardan (`~/.claude/.credentials.json`, `~/.codex/auth.json` y, en macOS, el Llavero para Claude, con la herramienta `security` del sistema). No las copia, no las renueva y no las guarda en otro sitio.
- Las carpetas de cuentas adicionales se crean con permisos `0700`.
- La configuración de avisos, que puede incluir el token de tu servidor ntfy, se guarda con permisos `0600`. En Windows vive en tu perfil de usuario.

**Inicio de sesión en servidores**

- El enlace de autorización va directo a Claude o a OpenAI; ninguna página del proyecto se interpone.
- El código de Claude que envías por ntfy no sirve por sí solo: el inicio de sesión usa PKCE y la otra mitad de la llave nunca sale del servidor. Además caduca en minutos y solo se puede usar una vez.
- Cada inicio de sesión usa un tema de ntfy nuevo y aleatorio de 80 bits que se descarta al terminar.

**Avisos**

- El tema de ntfy se genera con un generador criptográfico (`secrets`) y tiene 80 bits de azar, así que no se puede adivinar.
- Puedes usar tu propio servidor ntfy con token: `luse avisos --servidor https://tu-ntfy --token TU_TOKEN`.
- La configuración que llega desde el panel se valida: servidor `http(s)`, tema con caracteres `A-Z a-z 0-9 - _` y umbrales y eventos de una lista cerrada.

**Sistema**

- Ningún instalador requiere permisos de administrador: los de Linux y macOS escriben solo en tu carpeta personal y el de Windows se instala por usuario.
- En macOS, Close & Go pide tu contraseña la primera vez para crear `/etc/sudoers.d/luse`, una regla que solo permite `pmset disablesleep 1` y `pmset disablesleep 0`. El desinstalador la elimina.
- Los timers de systemd son de usuario (`systemctl --user`), no del sistema.
- Close & Go guarda tus ajustes de energía antes de cambiarlos y los restaura al apagarlo o al desinstalar.
- En Linux los procesos se lanzan con listas de argumentos; cuando hace falta un script, los valores van escapados con `shlex.quote`.
- La app de Windows y macOS aplica una política de contenido (CSP) que solo permite recursos propios.

## Cómo lo validamos

- **Pruebas automáticas en cada push y pull request** con GitHub Actions: pruebas unitarias en Python 3.8 y en la última versión, pruebas de Rust, `cargo clippy` y comprobación de sintaxis de los scripts y de la interfaz.
- **Mismos casos en Python y Rust:** [pruebas/casos-renovar.json](pruebas/casos-renovar.json) asegura que Linux, Windows y macOS decidan igual.
- **Cadena de suministro:** las acciones de GitHub están fijadas por hash de commit, Rust compila con `--locked` y Dependabot revisa cada semana las acciones y las dependencias de Rust.
- **Instaladores desde el código público:** el instalador de Windows y la app de macOS se compilan en GitHub Actions a partir de la etiqueta de la versión, nunca en una máquina personal. En macOS, el script de instalación comprueba el SHA256 de la descarga.
- **Dependencias mínimas:** en Linux, LUSE usa solo la biblioteca estándar de Python.

## Límites conocidos

- En `ntfy.sh`, quien conozca el tema puede leer tus avisos. Por eso es largo y aleatorio; si prefieres control total, usa tu propio servidor con token.
- Los endpoints de uso no son una API pública documentada y pueden cambiar sin aviso.
- El instalador de Windows no está firmado con un certificado de código, así que Windows puede mostrar un aviso de SmartScreen la primera vez.
- La app de macOS no tiene firma de desarrollador de Apple ni está notarizada. Por eso se instala desde la Terminal con `macos.sh`, que quita la marca de cuarentena después de comprobar el SHA256.
