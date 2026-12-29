# corvnox-platform — index

English | [Español](../es/00-index.md) · [Docs root](../README.md)

## Purpose

Platform abstraction, PTY adapter and window-material contract layer for Corvnox
Terminal. Portable code depends only on OS-neutral contracts in
`corvnox_platform::pty` and `corvnox_platform::window_material`; OS-specific
syscalls and FFI live in isolated backend modules so higher layers (`session`,
tools, tests) stay portable.

## Current milestone

Single crate v0.1.0 (edition 2024, MSRV 1.100, package `corvnox-platform`):

- `src/pty/`: `PtyBackend`, `PtyHandle: Send`, `SpawnSpec`, `PtySize`,
  `PtyError`, `ReadOutcome`, `WriteOutcome`, `ExitInfo`, `ReplayBackend`,
  `NullBackend`; no OS calls and no `unsafe`.
- `src/window_material/`: pure window background-material contract:
  `WindowMaterial {Solid, Transparent, Blur, Acrylic, Mica, Vibrancy}`,
  `TransparencyFallback {Solid, Dim, None}`, `MaterialRequest`,
  `MaterialResolution`, `HostPlatform`, `Compositor`, `PlatformInfo`,
  `resolve_material`, `apply_material`, and `current_platform_info`; no OS calls
  or `unsafe`.
- Linux material detection is a pure env probe (`detect_linux_material_from_env`
  / `unix::window_material::detect_from_env`): Hyprland and KWin report
  compositor-managed blur plus a hint, GNOME/Mutter, Sway, generic Wayland and
  X11 support transparency without native blur, empty environments are solid
  only, `reduced_transparency` is always `false`, and no compositor rules are
  edited.
- `src/unix/`: `UnixBackend` using `posix_openpt`/`grantpt`/`unlockpt`/
  `ptsname_r`, `TIOCSWINSZ`, `setsid`, `TIOCSCTTY`, `dup2`, non-blocking master
  I/O and process-group `SIGKILL`; Linux material apply is a pure no-op wrapper.
- `src/windows/window_material.rs`: real DWM backdrop adapter behind
  `cfg(windows)` (`DWMWA_SYSTEMBACKDROP_TYPE`, frame extension, optional
  immersive dark mode); other Windows modules remain skeletons.
- `src/macos/window_material.rs`: contract adapter only; vibrancy/glass backend
  pending, non-solid requests resolve to an honest solid fallback.
- 16 integration tests in four files plus `tests/support/`, unit tests for
  material resolution and Linux detection, and one replay bench.
- Not yet: login-shell/integration policy, non-UTF-8 argv/env, signal/job control
  API, Windows ConPTY, macOS Cocoa/vibrancy backend, CI workflow.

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
`src/unix/` and the Windows DWM FFI in `src/windows/`; portable `pty` and
`window_material` modules have none.

## License

- Code: `GPL-3.0-or-later` (`../../LICENSE`, `../../NOTICE`).
- Documentation: `CC-BY-SA-4.0` unless stated otherwise; code snippets inherit
  `GPL-3.0-or-later`.
