# corvnox-platform — index

English | [Español](../es/00-index.md) · [Docs root](../README.md)

## Purpose

Platform abstraction and PTY adapter layer for Corvnox Terminal. Portable code
depends only on OS-neutral contracts in `corvnox_platform::pty`; OS-specific
syscalls live in isolated backend modules so higher layers (`session`, tools,
tests) stay portable.

## Current milestone

Single crate v0.1.0 (edition 2024, MSRV 1.100, package `corvnox-platform`):

- `src/pty/`: `PtyBackend`, `PtyHandle: Send`, `SpawnSpec`, `PtySize`,
  `PtyError`, `ReadOutcome`, `WriteOutcome`, `ExitInfo`, `ReplayBackend`,
  `NullBackend`; no OS calls and no `unsafe`.
- `src/unix/`: `UnixBackend` using `posix_openpt`/`grantpt`/`unlockpt`/
  `ptsname_r`, `TIOCSWINSZ`, `setsid`, `TIOCSCTTY`, `dup2`, non-blocking master
  I/O and process-group `SIGKILL`; owns all current `unsafe`.
- `SpawnSpec` supports program, arguments, working directory, environment
  overrides, environment clearing and initial size.
- `src/windows/` and `src/macos/` are documentation-only skeletons compiled only
  on their targets; they make no OS calls and implement nothing yet.
- 14 integration tests in three files plus `tests/support/`; one replay bench.
- Not yet: login-shell/integration policy, non-UTF-8 argv/env, signal/job control
  API, real Windows ConPTY or macOS native adapters, CI workflow.

## Documentation map

| # | English | Español |
|---|---|---|
| 00 | [Index](00-index.md) | [Índice](../es/00-index.md) |
| 01 | [Specification](01-specification.md) | [Especificación](../es/01-specification.md) |
| 02 | [Build](02-build.md) | [Compilación](../es/02-build.md) |
| 03 | [Usage](03-usage.md) | [Uso](../es/03-usage.md) |
| 04 | [Requirements](04-requirements.md) | [Requisitos](../es/04-requirements.md) |

## Dependencies and direction

| Crate | Source | Used for |
|---|---|---|
| `corvnox-types` | path `../libs/types` | `CellSize` for `PtySize::from_cells` |
| `libc` 0.2 | crates.io, `cfg(unix)` only | Unix PTY and `ioctl`/`fcntl` calls |

Direction: `session`/hosts -> `corvnox-platform` -> `corvnox-types`; no async
runtime; no lower layer depends on this crate. `unsafe` is confined to
`src/unix/`; the portable `pty` module has none.

## License

- Code: `GPL-3.0-or-later` (`../../LICENSE`, `../../NOTICE`).
- Documentation: `CC-BY-SA-4.0` unless stated otherwise; code snippets inherit
  `GPL-3.0-or-later`.
