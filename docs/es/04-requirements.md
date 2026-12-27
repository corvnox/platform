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

## No funcionales

- Crate único `corvnox-platform`; sin runtime asíncrono; `libc` solo en Unix.
- Diseño RFMT bajo `src/`: `lib.rs`/`mod.rs` de solo cableado, una
  responsabilidad por archivo, `tests/` acorde a responsabilidades, `benches/`
  para el bench de replay.
- Backends replay/null deterministas para pruebas; las pruebas PTY reales
  sondean con plazos acotados y sin red.
- Documentación bilingüe EN/ES de como máximo 100 líneas cada una con enlaces
  relativos válidos.
- GPL-3.0-or-later con cabecera SPDX en fuente/pruebas/bench; docs CC-BY-SA-4.0.

## Seguridad

- `unsafe` se deniega en todo el crate salvo `src/unix/`, donde cada bloque
  declara su invariante `SAFETY`; `unsafe_op_in_unsafe_fn` está denegado.
- La propiedad de descriptores e hijos es RAII (`OwnedFd`, `File`, `Child`); los
  fallos parciales de arranque devuelven errores, soltar handles mata y cosecha el
  hijo, y `kill` ignora `ESRCH`/`NotFound` pero reporta otros errores.
- La configuración del hijo duplica el esclavo solo en stdio y limpia
  close-on-exec; maestro/esclavo son close-on-exec donde aplica y el maestro es
  no bloqueante.
- `SpawnSpec` pasa programa/argumentos directamente a `Command` sin análisis de
  shell; la librería no registra contenidos de archivos, bytes de terminal ni
  entorno.
- Los esqueletos `windows` y `macos` no contienen `unsafe` ni llamadas al SO.

## Compatibilidad

- Linux y otros objetivos `cfg(unix)` usan `UnixBackend`; los módulos `windows`
  y `macos` son esqueletos condicionados por cfg sin implementación todavía.
- Edición 2024, toolchain fijado 1.100.0, MSRV 1.100; `libc = "0.2"` en Unix;
  `corvnox-types` por ruta local en staging.
- API pública pre-1.0 (`0.1.0`); puede haber cambios incompatibles antes de 1.0.
- Las pruebas PTY reales requieren `/bin/sh`, `stty`, `sleep` y `/dev/ptmx` +
  `/dev/pts` escribibles; plataformas sin ellos aún pueden correr replay/null.

## Intencionalmente no implementado todavía

- Sin implementación de ConPTY, consola Win32, IME, DPI ni portapapeles Windows.
- Sin backend macOS de Cocoa, accesibilidad, IME, portapapeles ni PTY Darwin
  dedicado; macOS aún compila el backend Unix.
- Sin política de shell de login/integración, argv/entorno no UTF-8, señales o
  control de trabajos genérico más allá de `SIGKILL`, emulación de terminal ni
  integración de UI.
- Sin workflow de CI en el repositorio; `deny.toml` existe pero no está conectado
  al CI.

## Pruebas y próximos pasos

- Catorce pruebas de integración cubren contratos replay/null, constructor de
  spawn y conversión de celdas, cwd/entorno/clear_env Unix, salida PTY tras exit,
  tamaño inicial y tras arrancar, ida y vuelta de entrada, señal de kill, EOF,
  errores de programa inexistente y E/S vacía; el bench de replay mide el
  rendimiento de ida y vuelta.
- Próximos pasos: pruebas de humo en objetivos reales para los esqueletos
  Windows/macOS cuando se implementen, más pruebas de rutas de fallo de arranque,
  y conexión del CI a las barreras documentadas.
