# Close & Go

Activa el interruptor en el panel (o `close-go on`) y cierra la tapa: la pantalla se apaga, pero la laptop no se suspende y tus agentes siguen trabajando. Mientras está activo, el panel muestra un icono de laptop.

- En Linux bloquea la suspensión con `systemd-inhibit` (o `elogind-inhibit` sin systemd) y ajusta temporalmente el gestor de energía de KDE, XFCE, Cinnamon o MATE para que la tapa solo apague la pantalla.
- Con la tapa cerrada y sin cargador pasa al perfil de ahorro de energía; al abrir la tapa o conectar el cargador vuelve a tu perfil.
- En Windows cambia la acción de la tapa a «No hacer nada» con `powercfg`, mantiene el equipo despierto y apaga la pantalla en cuanto cierras la tapa.
- En macOS usa `pmset disablesleep`. La primera vez pide tu contraseña para crear una regla en `/etc/sudoers.d/luse` que solo permite ese comando; después ya no la pide.
- En todos los sistemas la pantalla se apaga al cerrar la tapa, salvo que tengas un monitor externo conectado: así sigues trabajando en él.
- Al desactivarlo restaura tu configuración. Se apaga solo si la batería baja al 10% sin cargador y no se mantiene tras reiniciar.
- Solo aparece en equipos con tapa. En una computadora de escritorio, la página de información (ⓘ) lo marca como no disponible.

[Volver al README](../README.md)
