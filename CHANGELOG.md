# Novedades

## 1.4.0

- **LUSE llega a macOS** (beta): icono en la barra de menús, multicuentas con el Llavero, Fresh Start, Close & Go, avisos, recursos y el comando `luse`. Se instala con un comando en la Terminal.
- **Windows deja de parecer sospechoso para el antivirus:** ya no crea una tarea programada ni abre PowerShell oculto. El comando de la terminal se instala como `luse.exe` y el PATH se edita sin scripts. Por eso desaparece «Despertar el equipo» del Fresh Start: ahora corre mientras LUSE está abierto.
- **Más estable en los tres sistemas:** las credenciales y la configuración se escriben de forma atómica y conservan sus permisos; si un cambio de cuenta falla a la mitad, se deshace; la app ya no se congela al editar cuentas.
- Cambiar de cuenta detecta mejor si Claude Code o Codex siguen abiertos y ya no confunde Claude Code con la app de escritorio de Claude.

## 1.3.7

- **Abrir en terminal arranca Claude o Codex de una vez** con la cuenta elegida. En Windows abre una consola nueva con la cuenta ya puesta; antes podía fallar al pasar por Windows Terminal.
- **El nombre de cada cuenta es su correo** hasta que le pongas otro; si lo borras, vuelve al correo.
- **LUSE ya no muestra el nombre de otra cuenta:** comprueba que la identidad corresponda a la sesión guardada. Si no coincide, muestra la cuenta sin nombre en vez de uno equivocado.
- En Windows, la cuenta predeterminada guarda su identidad donde la leen Claude Code y LUSE, y con `CLAUDE_CONFIG_DIR` o `CODEX_HOME` definidos se abre la carpeta correcta.
- Si la primera búsqueda de actualizaciones falla (por ejemplo, sin red al encender), LUSE vuelve a intentarlo a los 10 minutos.

## 1.3.6

- **Abrir en terminal:** cada cuenta abre su propia terminal con su configuración, así puedes trabajar con varias cuentas a la vez. En Windows usa Windows Terminal si está instalado y pone el nombre de la cuenta en la pestaña.
- **Usar en este equipo** reemplaza a «Usar en la terminal» y sigue cambiando la cuenta predeterminada.
- Comandos `luse terminal <cuenta>` y `luse env <cuenta>`.

## 1.3.5

- **Actualización automática en Windows:** LUSE busca versiones nuevas cada 6 horas; cuando hay una, aparece un punto azul en Información y se instala con un clic. A partir de esta versión ya no hace falta descargar el instalador a mano.
- **Conexiones más seguras en Windows:** las consultas de uso y los avisos usan TLS con intercambio de claves post-cuántico.
- **Restablecer cierra todas las sesiones:** cierra la sesión de cada cuenta de Claude y Codex del equipo, también las carpetas `.claude-N` y `.codex-N` que no estaban en la lista, para que ninguna cuenta reaparezca después.
- **Eliminar una cuenta borra sus credenciales** aunque falle el cierre de sesión de la CLI.
- El plan de Claude en Windows se muestra como Max o Pro en lugar del nombre interno del nivel.
- Dependencias de Windows al día.

## 1.3.4

- **Muchas cuentas sin desbordarse:** con 5, 10 o más cuentas solo se desplaza la lista; la cabecera, Close & Go, Fresh Start y la barra de recursos quedan fijos, y la ventana nunca pasa del alto de la pantalla.
- **Cuentas de Fresh Start** debajo de su título, en un recuadro que crece con ellas y se desplaza a partir de unas filas, sin encimarse con el texto ni con los días.
- **Registro de errores** en la página de información (ⓘ): fallos, cierres inesperados y errores de Fresh Start con fecha, origen y repeticiones, con **Copiar informe** para reportarlos. Un punto rojo en ⓘ avisa si hay errores nuevos. En la terminal: `luse --errores`.
- **Usar en la terminal** funciona en Windows aunque tengas abierta la app de escritorio de Claude: antes la confundía con Claude Code en ejecución y no dejaba cambiar de cuenta.
- **Iniciar con Windows:** si la bandeja aún no está lista al iniciar sesión, LUSE reintenta en lugar de quedarse sin icono, y los fallos al activarlo quedan en el registro.

## 1.3.3

- **Iniciar con Windows** vuelve a registrarse una sola vez, al activarlo, y LUSE ya no espera al arrancar. Esa espera y reescribir la entrada de inicio en cada arranque hacían que algunos antivirus lo marcaran como sospechoso.

## 1.3.2

- **Reinicios disponibles de Claude y Codex:** cuántos tienes y cuándo vence el más próximo, con un botón **Aplicar** que abre la página oficial para usarlos.
- **Inicio de sesión más claro:** LUSE abre el navegador y además muestra el enlace y los QR, uno debajo del otro, con una explicación de para qué sirve cada uno y de por qué es seguro. El QR de Codex es más pequeño.
- **Iniciar con Windows** vuelve a funcionar: LUSE renueva su entrada de inicio en cada arranque y espera a que Windows termine de cargar.
- **Usar en la terminal** aparece en Windows aunque no tengas una cuenta predeterminada.
- El tema de ntfy se muestra completo y los textos explican cómo suscribirte desde la app.

## 1.3.1

- **Página de información (ⓘ):** versión, qué funciones tienes activas, **Restablecer** y créditos, para dejar más limpias la pantalla principal y la configuración.
- **Close & Go solo en equipos con tapa:** en una computadora de escritorio desaparece de la pantalla principal y la información lo marca como no disponible.
- **Comando `luse` en Windows:** el instalador lo agrega a la terminal, con los mismos comandos que en Linux.
- El **menú ⋮** de las cuentas ahora flota sobre la lista en Windows y GNOME, sin empujar el contenido.

## 1.3.0

- El comando ahora se llama como el proyecto: `luse login`, `luse avisos`, `luse cuentas`… (antes `ai-uso`).
- **Inicio de sesión en servidores sin escribir códigos:** el código de Claude llega al servidor desde el celular por ntfy.
- **QR para suscribirte a los avisos**, en la terminal y en la pestaña Avisos.
- **Bandeja de Windows más clara:** cada cuenta en una pastilla con el color de su servicio, borde de aviso al 80 y 95 % y detalle de sesión, reinicio y semana al pasar el mouse.
- Avisos redactados de forma más clara y sin emojis.
- Nuevo [SECURITY.md](SECURITY.md): qué datos salen de tu equipo, cómo se protegen y cómo reportar vulnerabilidades.

## 1.2.3

- Cuentas con **avatar de iniciales** y un **menú ⋮** estilo Google para cambiar nombre, ocultar, usar en la terminal o cerrar sesión.
- **Arrastra** las cuentas para ordenarlas; también con el teclado.
- Quitar una cuenta pide confirmación en la misma fila.

## 1.2.2

- **Cambia el nombre** con que se muestra cada cuenta; las iniciales salen del nuevo nombre.
- **Ordena** las cuentas y elige cuáles **se muestran en la barra**. Si ocultas todas, queda solo el logo de LUSE.

## 1.2.1

- **Varias cuentas** de Claude y de Codex, con iniciales automáticas junto al icono: añadir, cambiar la cuenta de la terminal y cerrar sesión con un clic.
- `luse login` inicia sesión desde la terminal con un **QR** para entrar desde el celular, también en servidores por SSH.
- Si el botón **Iniciar sesión** no puede abrir la CLI, el panel lo explica (por ejemplo, «Codex no está instalado») y ofrece **Instalar**.
- Windows busca Claude y Codex también en WinGet, Scoop y `Program Files\nodejs`.

## 1.2.0

- **Avisos al celular** con ntfy: Fresh Start, umbrales de uso, refresco listo y sesión vencida.
- Configuración ordenada en tres pestañas: General, Fresh Start y Avisos; cabe completa incluso en pantallas bajas.
- Activa o desactiva Claude o Codex desde **Configuración › General**.
- Fresh Start elige por defecto las cuentas con sesión iniciada: solo Claude, solo Codex o ambas.
- Nuevo icono de Fresh Start: un reloj coronado de flamas.
- La bandeja de Windows estrena el diseño número, que ahora es el predeterminado.
- Nuevo logo de LUSE, ahora también en la cabecera del panel, en el panel sin datos y en el selector de widgets de KDE.
- El auto-inicio pasa a llamarse **Fresh Start** (`luse fresh-start`; `luse auto-inicio` sigue funcionando).
- Si una sesión vence, el panel lo dice («Sesión vencida») y ofrece el botón **Iniciar sesión**.
- Close & Go apaga la pantalla al cerrar la tapa en Windows y GNOME, salvo con monitor externo.
- CI más rápido y dependencias actualizadas.

## 1.1.0

- Fresh Start: arranca las cuotas de Claude y Codex con horario y días.
- Versión para Windows 10 y 11 (beta).
- Configuración en el panel, recursos CPU, RAM y GPU, y botón Restablecer.
- Botón de inicio de sesión para Claude y Codex.
- Instalador de Windows para x64 y ARM64.
- Nuevo nombre: LUSE.
