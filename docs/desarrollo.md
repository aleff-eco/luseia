# Desarrollo

```bash
python3 -m unittest discover -s pruebas      # lógica de Linux
cd windows && cargo test -p luse-core        # lógica de Windows y macOS, con los mismos casos
```

Para compilar el instalador de Windows en local, compila antes el comando de la terminal y cópialo a `windows/app/binaries/luse-cli-<target>.exe`, como hace el CI. En macOS es igual, sin `.exe`, y `npx @tauri-apps/cli build` genera `LUSE.app`.

Los casos de [pruebas/casos-renovar.json](../pruebas/casos-renovar.json) se comparten entre Python y Rust para que ambas versiones decidan igual. GitHub Actions ejecuta las pruebas en cada push y pull request y adjunta los instaladores de Windows y macOS como artefactos; al subir una etiqueta `v*` crea un borrador del release con los instaladores, que se publica desde GitHub.

[Volver al README](../README.md)
