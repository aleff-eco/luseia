# Política de firma de código

Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org).

## Qué se firma

Los instaladores de Windows publicados en [Releases](https://github.com/aleff-eco/luseia/releases) y los programas que contienen (`luse.exe` y el comando `luse` para la terminal). Solo se firman versiones compiladas por GitHub Actions desde este repositorio público, a partir de una etiqueta `v*`.

## Roles

- **Autores y revisores:** [aleff-eco](https://github.com/aleff-eco). Todo cambio de colaboradores externos entra por pull request revisado.
- **Aprobación de firmas:** [aleff-eco](https://github.com/aleff-eco). Cada solicitud de firma se aprueba a mano en SignPath.

Todas las cuentas con acceso al repositorio y a SignPath usan autenticación de dos factores.

## Privacidad

LUSE no envía información a otros sistemas salvo para lo que el usuario usa o activa: consultar el uso a Anthropic y OpenAI con sus propias credenciales, los avisos opcionales por ntfy y la descarga de las CLI oficiales si pulsa **Instalar**. El detalle está en [SECURITY.md](SECURITY.md).
