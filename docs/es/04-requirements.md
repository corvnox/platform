# corvnox-platform — requisitos

## Funcionales
- Ofrecer contratos `PtyBackend`/`PtyHandle` neutrales al SO: `read` no
  bloqueante (`Data`, `WouldBlock`, `Eof`), `write` no bloqueante (`Written`,
  `WouldBlock`), `resize(PtySize)`, `try_wait`, `wait` y `kill`.
- `SpawnSpec` lleva programa, argumentos, directorio de trabajo opcional,
  sobrescrituras de entorno, limpieza de entorno y `PtySize` inicial; los
  constructores producen un valor con tamaño 24x80 y entorno heredado por defecto.
- `PtySize` guarda filas/columnas y píxeles opcionales, convierte desde
  `corvnox_types::CellSize` saturando en `u16::MAX`, e implementa `Default`
  (ceros), `Hash`, `PartialEq`/`Eq`.
- `ExitInfo` informa `code: Option<i32>` y `signal: Option<i32>`, con
  constructores `exited`/`signaled` y `success()`.
- `UnixBackend` asigna un par PTY, arranca un hijo en nueva sesión y grupo de
  procesos con el esclavo como terminal de control y stdio, aplica directorio y
  entorno, fija el tamaño inicial, mantiene el maestro no bloqueante, mapea
  `EIO`/`BrokenPipe` a EOF/cerrado, redimensiona con `TIOCSWINSZ`, cosecha el
  hijo y mata el grupo en `kill`/drop.
- `ReplayBackend` programa chunks de salida y exit y captura escrituras,
  redimensionados y kill; `NullBackend` informa EOF inmediato y exit 0 correcto.
- `src/pty` portable no contiene llamadas al SO ni `unsafe`; `PtyError` expone
  variantes tipadas `Io`, `Unsupported` y `Closed`.
- Ofrecer el contrato puro `window_material`: `WindowMaterial`, fallback,
  petición/resolución, `HostPlatform`, `Compositor`, `PlatformInfo`,
  `resolve_material`, `apply_material`, `current_platform_info`. Orden: `prefer`
  -> fondo/`blur` -> transparencia reducida -> capacidad -> fallback;
  `compositor_blur` solo si el compositor posee el blur; `hint` lleva guía;
  fallbacks reportan motivo estático.
- La detección Linux es sonda pura de entorno (Hyprland/KWin informan blur del
  compositor con pista; GNOME/Mutter, Sway, Wayland genérico y X11 solo
  transparencia; desconocido solo sólido), nunca edita reglas del compositor y
  reporta `reduced_transparency = false`; `apply_material` en Linux ignora el
  handle y devuelve la resolución pura.
- Windows implementa backdrop DWM (`cfg(windows)`): Blur/Acrylic -> transient,
  Mica -> main-window backdrop, extensión de marco para blur/acrylic y modo
  oscuro opcional; modos no soportados, handles nulos y fallos DWM resuelven a
  sólido con motivo. macOS mantiene pendiente vibrancy y resuelve no sólidos a
  sólido.

## No funcionales
- Crate único `corvnox-platform`; sin runtime asíncrono; `libc` solo en Unix.
- Los helpers portables de `window_material` toman datos inyectados
  (`PlatformInfo`, mapa de entorno) y no hacen llamadas al SO ni `unsafe`.
- Diseño RFMT bajo `src/`: `lib.rs`/`mod.rs` de solo cableado, una
  responsabilidad por archivo, `tests/` acorde a responsabilidades, `benches/`
  para el bench de replay.
- Backends replay/null deterministas para pruebas; las pruebas PTY reales
  sondean con plazos acotados y sin red.
- Documentación bilingüe EN/ES de como máximo 100 líneas cada una con enlaces
  relativos válidos.
- GPL-3.0-or-later con cabecera SPDX en fuente/pruebas/bench; docs CC-BY-SA-4.0.

## Seguridad
- `unsafe` se deniega en todo el crate salvo `src/unix/` y la FFI DWM de
  `src/windows/window_material.rs`; cada bloque declara su `SAFETY` y
  `unsafe_op_in_unsafe_fn` está denegado.
- La propiedad de descriptores e hijos es RAII (`OwnedFd`, `File`, `Child`); los
  fallos parciales de arranque devuelven errores, soltar handles mata y cosecha el
  hijo, y `kill` ignora `ESRCH`/`NotFound` pero reporta otros errores.
- La configuración del hijo duplica el esclavo solo en stdio y limpia
  close-on-exec; maestro/esclavo son close-on-exec donde aplica y el maestro es
  no bloqueante.
- `SpawnSpec` pasa programa/argumentos directamente a `Command` sin análisis de
  shell; la librería no registra contenidos de archivos, bytes de terminal ni
  entorno.
- Las llamadas DWM de Windows validan handles antes de la FFI, usan solo puntos
  `dwmapi` revisados y caen a sólido ante fallo; el resto de esqueletos
  Windows/macOS no contiene `unsafe` ni llamadas al SO. Aplicar material nunca
  entra en pánico.

## Compatibilidad
- Linux y otros objetivos `cfg(unix)` usan `UnixBackend`; el módulo Windows está
  condicionado por cfg con adaptador DWM real y esqueletos de PTY/UI; macOS está
  condicionado por cfg con contrato de materiales pendiente y esqueletos. Los
  builds Linux nunca compilan archivos Windows/macOS.
- Edición 2024, toolchain fijado 1.100.0, MSRV 1.100; `libc = "0.2"` en Unix;
  `corvnox-types` por ruta local en staging.
- API pública pre-1.0 (`0.1.0`); puede haber cambios incompatibles antes de 1.0.
- Las pruebas PTY reales requieren `/bin/sh`, `stty`, `sleep` y `/dev/ptmx` +
  `/dev/pts` escribibles; plataformas sin ellos aún pueden correr replay/null.
## Intencionalmente no implementado todavía
- Sin implementación de ConPTY, consola Win32, IME, DPI ni portapapeles Windows
  (solo materiales de ventana).
- Sin Cocoa, accesibilidad, IME, portapapeles, backend nativo de vibrancy ni PTY
  Darwin dedicado en macOS; macOS aún compila el backend Unix y reporta fallback
  sólido de materiales.
- Sin política de shell de login/integración, argv/entorno no UTF-8, señales o
  control de trabajos genérico más allá de `SIGKILL`, emulación de terminal ni
  integración de UI.
- Sin workflow de CI en el repositorio; `deny.toml` existe pero no está conectado
  al CI.
## Pruebas y próximos pasos
- Dieciséis pruebas de integración cubren contratos replay/null, constructor de
  spawn y conversión de celdas, cwd/entorno/clear_env Unix, salida PTY tras exit,
  tamaño inicial y tras arrancar, ida y vuelta de entrada, señal de kill, EOF,
  errores de programa inexistente, E/S vacía y la ida y vuelta pública de materiales
  de ventana; 26 unitarios cubren resolución de materiales y detección Linux; el
  bench de replay mide el rendimiento de ida y vuelta.
- Próximos pasos: pruebas de humo de materiales macOS/Windows en objetivos reales, más pruebas de fallos de arranque y conexión del CI a las barreras.
