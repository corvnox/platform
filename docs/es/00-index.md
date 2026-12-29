# corvnox-platform — índice

[English](../en/00-index.md) | Español · [Raíz de docs](../README.md)

## Propósito

Capa de abstracción de plataforma, adaptador PTY y contrato de materiales de
ventana para Corvnox Terminal. El código portable depende solo de contratos
neutrales en `corvnox_platform::pty` y `corvnox_platform::window_material`; las
llamadas al SO y FFI viven en módulos de backend aislados para que las capas
superiores (`session`, herramientas, pruebas) sigan siendo portables.

## Hito actual

Crate único v0.1.0 (edición 2024, MSRV 1.100, paquete `corvnox-platform`):

- `src/pty/`: `PtyBackend`, `PtyHandle: Send`, `SpawnSpec`, `PtySize`,
  `PtyError`, `ReadOutcome`, `WriteOutcome`, `ExitInfo`, `ReplayBackend`,
  `NullBackend`; sin llamadas al SO y sin `unsafe`.
- `src/window_material/`: contrato puro de materiales de fondo de ventana:
  `WindowMaterial {Solid, Transparent, Blur, Acrylic, Mica, Vibrancy}`,
  `TransparencyFallback {Solid, Dim, None}`, `MaterialRequest`,
  `MaterialResolution`, `HostPlatform`, `Compositor`, `PlatformInfo`,
  `resolve_material`, `apply_material` y `current_platform_info`; sin llamadas al
  SO ni `unsafe`.
- La detección Linux es una sonda pura de entorno (`detect_linux_material_from_env`
  / `unix::window_material::detect_from_env`): Hyprland y KWin informan blur
  gestionado por el compositor más una pista, GNOME/Mutter, Sway, Wayland
  genérico y X11 admiten transparencia sin blur nativo, entornos vacíos son solo
  sólidos, `reduced_transparency` es siempre `false` y no se editan reglas del
  compositor.
- `src/unix/`: `UnixBackend` mediante `posix_openpt`/`grantpt`/`unlockpt`/
  `ptsname_r`, `TIOCSWINSZ`, `setsid`, `TIOCSCTTY`, `dup2`, E/S no bloqueante del
  maestro y `SIGKILL` al grupo; aplicar material en Linux es un wrapper puro sin
  efecto.
- `src/windows/window_material.rs`: adaptador DWM real tras `cfg(windows)`
  (`DWMWA_SYSTEMBACKDROP_TYPE`, extensión de marco, modo oscuro opcional); el
  resto de módulos Windows siguen siendo esqueletos.
- `src/macos/window_material.rs`: solo adaptador de contrato; backend de
  vibrancy/glass pendiente, las peticiones no sólidas resuelven a fallback sólido
  honesto.
- 16 pruebas de integración en cuatro archivos más `tests/support/`, pruebas
  unitarias de resolución de materiales y detección Linux, y un bench de replay.
- Pendiente: política de shell de login/integración, argv/entorno no UTF-8, API
  de señales/control de trabajos, ConPTY en Windows, backend Cocoa/vibrancy en
  macOS y workflow de CI.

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
en `src/unix/` y en la FFI DWM de `src/windows/`; los módulos portables `pty` y
`window_material` no tienen ninguno.

## Licencia

- Código: `GPL-3.0-or-later` (`../../LICENSE`, `../../NOTICE`).
- Documentación: `CC-BY-SA-4.0` salvo que se indique otra cosa; los fragmentos
  de código heredan `GPL-3.0-or-later`.
