# Varias cuentas

Puedes usar LUSE con una sola cuenta o con varias: por ejemplo, tres de Claude y ninguna de Codex. Cada cuenta vive en su propia carpeta (`~/.claude-2`, `~/.codex-2`…), como ya lo admiten las CLI oficiales con `CLAUDE_CONFIG_DIR` y `CODEX_HOME`.

- **Nombre e iniciales automáticos**: cada cuenta se muestra con su correo, y las iniciales salen de él (ana.lopez@… → AN). Aparecen junto al icono cuando tienes más de una del mismo servicio.
- **Menú ⋮**: cada cuenta tiene su menú con Cambiar nombre, Ocultar de la barra, Abrir en terminal, Usar en este equipo y Cerrar sesión y quitar.
- **Abrir en terminal**: abre una terminal nueva con esa cuenta, ya dentro de Claude o Codex, y solo su configuración (`settings.json`, `CLAUDE.md` y skills de su carpeta). Puedes tener varias abiertas a la vez, cada una con una cuenta distinta, incluso en el mismo proyecto.
- **Usar en este equipo**: la vuelve la cuenta predeterminada, la que usan las terminales normales y los editores.
- **Cambiar nombre**: pones el nombre con que se muestra la cuenta («Aleff trabajo» → AT). Útil si tus cuentas se llaman igual. Déjalo vacío para volver al correo.
- **Ordenar**: arrastra la manija ⠿ (o usa ↑ ↓ con ella enfocada) para elegir el orden de las cuentas en la barra, el dashboard y Fresh Start.
- **Mostrar u ocultar en la barra**: quitas una cuenta de la barra sin dejar de consultarla; sigue en el dashboard, en Fresh Start y en los avisos. Si ocultas todas, la barra muestra solo el logo de LUSE.
- **Añadir**: en **Configuración › General › Añadir cuenta** (o `luse cuentas agregar claude`) se abre el inicio de sesión con su QR.
- **Usar**: hace que `claude` o `codex` en tu terminal usen esa cuenta. Cierra Claude Code o Codex antes de cambiar.
- **Cerrar sesión y quitar**: pide confirmación, cierra la sesión con el logout oficial, borra la carpeta que creó LUSE y la quita del panel, del Fresh Start y de los avisos.
- **Fresh Start y avisos** funcionan por cuenta: eliges cuáles se inician y los avisos dicen de cuál hablan («Claude · AE al 90 %»).

```console
$ luse cuentas
Claude       AE   Aleff Espinosa · Max  (principal)
Claude-2     MR   Mario Ruiz · Pro
Claude-3     AT   Ana Torres · Max

$ luse cuentas nombre Claude-2 Aleff trabajo
$ luse cuentas ocultar Claude-3
$ luse cuentas subir Claude-2
```

[Volver al README](../README.md)
