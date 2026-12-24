# corvnox-platform — resumen

[English](../en/00-index.md) | Español · [Docs root](../README.md)

## Propósito

Abstracción de plataforma para las PTY de Corvnox Terminal. El código portable
depende solo de contratos neutrales respecto al SO; las llamadas específicas de
plataforma viven en crates de backend aislados para que las capas superiores
(`session`, herramientas y pruebas) sigan siendo portables.

## Hito actual

Primer corte vertical, no la estructura objetivo completa.

- `crates/pty` (`corvnox-pty`): `PtyBackend`, `PtyHandle: Send`, `SpawnSpec`,
  `PtySize`, `PtyError`, `ReadOutcome`, `WriteOutcome`, `ExitInfo`,
  `ReplayBackend`, `NullBackend`. Sin llamadas al SO y sin `unsafe`.
- `crates/platform-unix` (`corvnox-platform-unix`): `UnixBackend` mediante
  `posix_openpt`/`grantpt`/`unlockpt`/`ptsname_r`, `TIOCSWINSZ`, `setsid`,
  `TIOCSCTTY`, `dup2`, E/S no bloqueante del maestro y `SIGKILL` al grupo de
  procesos.
- `SpawnSpec` admite programa, argumentos, directorio de trabajo, variables de
  entorno, limpieza del entorno y tamaño inicial.
- Pendiente: política de shell de login/integración, argv/entorno no UTF-8,
  API de señales/control de trabajos, backends macOS/Windows y matriz automática
  de aplicaciones PTY.

## Contratos y límites

- Toda propiedad de archivos, descriptores y procesos es RAII (`OwnedFd`,
  `Child`); al soltar el handle se mata y cosecha el grupo de procesos hijo.
- El descriptor maestro es no bloqueante; `WouldBlock` es un resultado normal.
- El `EIO` de EOF/slave cerrado en Linux se mapea a `ReadOutcome::Eof` o
  `PtyError::Closed`.
- `unsafe` queda confinado en `platform-unix`; cada bloque declara su invariante
  `SAFETY`. Los crates portables prohíben `unsafe`.
- Replay captura escrituras/redimensionados y programa salida/exit; Null es
  inerte.

## Compilación y pruebas

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Dependencias: `corvnox-types` por ruta local `../libs/types`; `libc` solo en
`platform-unix`. Las pruebas PTY reales requieren `/bin/sh`, comandos sin
depender de `/bin/true`, `stty` y `/dev/ptmx` + `/dev/pts` con escritura.

## Licencia

- Código: `GPL-3.0-or-later` (`../LICENSE`, `../NOTICE`).
- Documentación: `CC-BY-SA-4.0`; los fragmentos heredan `GPL-3.0-or-later`.
