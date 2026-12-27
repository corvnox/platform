# corvnox-platform — índice

[English](../en/00-index.md) | Español · [Raíz de docs](../README.md)

## Propósito

Abstracción de plataforma y capa adaptadora de PTY para Corvnox Terminal. El
código portable depende solo de contratos neutrales en `corvnox_platform::pty`;
las llamadas específicas de SO viven en módulos de backend aislados para que las
capas superiores (`session`, herramientas, pruebas) sigan siendo portables.

## Hito actual

Crate único v0.1.0 (edición 2024, MSRV 1.100, paquete `corvnox-platform`):

- `src/pty/`: `PtyBackend`, `PtyHandle: Send`, `SpawnSpec`, `PtySize`,
  `PtyError`, `ReadOutcome`, `WriteOutcome`, `ExitInfo`, `ReplayBackend`,
  `NullBackend`; sin llamadas al SO y sin `unsafe`.
- `src/unix/`: `UnixBackend` mediante `posix_openpt`/`grantpt`/`unlockpt`/
  `ptsname_r`, `TIOCSWINSZ`, `setsid`, `TIOCSCTTY`, `dup2`, E/S no bloqueante del
  maestro y `SIGKILL` al grupo de procesos; concentra todo el `unsafe` actual.
- `SpawnSpec` admite programa, argumentos, directorio de trabajo, sobrescrituras
  de entorno, limpieza de entorno y tamaño inicial.
- `src/windows/` y `src/macos/` son esqueletos solo de documentación, compilados
  solo en sus objetivos; no hacen llamadas al SO ni implementan nada todavía.
- 14 pruebas de integración en tres archivos más `tests/support/`; un bench de
  replay.
- Pendiente: política de shell de login/integración, argv/entorno no UTF-8, API
  de señales/control de trabajos, backends nativos reales Windows ConPTY o macOS
  y workflow de CI.

## Mapa de documentación

| # | English | Español |
|---|---|---|
| 00 | [Index](../en/00-index.md) | [Índice](00-index.md) |
| 01 | [Specification](../en/01-specification.md) | [Especificación](01-specification.md) |
| 02 | [Build](../en/02-build.md) | [Compilación](02-build.md) |
| 03 | [Usage](../en/03-usage.md) | [Uso](03-usage.md) |
| 04 | [Requirements](../en/04-requirements.md) | [Requisitos](04-requirements.md) |

## Dependencias y dirección

| Crate | Fuente | Se usa para |
|---|---|---|
| `corvnox-types` | ruta `../libs/types` | `CellSize` para `PtySize::from_cells` |
| `libc` 0.2 | crates.io, solo `cfg(unix)` | llamadas PTY Unix y `ioctl`/`fcntl` |

Dirección: `session`/hosts -> `corvnox-platform` -> `corvnox-types`; sin runtime
asíncrono; ninguna capa inferior depende de este crate. `unsafe` está confinado
en `src/unix/`; el módulo portable `pty` no tiene ninguno.

## Licencia

- Código: `GPL-3.0-or-later` (`../../LICENSE`, `../../NOTICE`).
- Documentación: `CC-BY-SA-4.0` salvo que se indique otra cosa; los fragmentos
  de código heredan `GPL-3.0-or-later`.
