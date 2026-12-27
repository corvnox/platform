# Especificación de corvnox-platform

## Responsabilidades

Ofrecer contratos de PTY neutrales respecto al SO y configuración de arranque de
procesos para Corvnox Terminal, más un backend Unix real. El crate posee solo el
ciclo de vida de descriptores y procesos; no analiza salida de terminal, no
gestiona paneles, no posee estado de terminal, no implementa UI ni ofrece
runtime asíncrono.

## Diseño de módulos (RFMT)

`src/lib.rs` es solo cableado y reexportaciones explícitas; los `mod.rs`
declaran hijos y curan reexportaciones.

| Ruta | Responsabilidad |
|---|---|
| `src/pty/traits.rs` | `PtyBackend`, `PtyHandle`, `ReadOutcome`, `WriteOutcome`, `ExitInfo` |
| `src/pty/spawn.rs` | `SpawnSpec` y métodos constructores |
| `src/pty/size.rs` | `PtySize` y conversión `from_cells(CellSize)` |
| `src/pty/error.rs` | `PtyError` (`Io`, `Unsupported`, `Closed`) |
| `src/pty/replay.rs` | `ReplayBackend` determinista y API de captura |
| `src/pty/null.rs` | `NullBackend` inerte |
| `src/unix/pty.rs` | `UnixBackend` y `UnixPtyHandle` implementando los contratos |
| `src/unix/spawn.rs` | Asignación PTY (`posix_openpt`/`ptsname_r`) y arranque del hijo |
| `src/unix/ioctl.rs` | Envoltorios `TIOCSWINSZ`, `FD_CLOEXEC`, `O_NONBLOCK` |
| `src/windows/{mod,conpty,console,ime,dpi,clipboard}.rs` | Esqueleto; solo `cfg(windows)`, sin llamadas al SO |
| `src/macos/{mod,pty,cocoa,ime,clipboard,accessibility}.rs` | Esqueleto; solo `cfg(target_os = "macos")`, sin llamadas al SO |

## API pública

- `PtyBackend: Send + Sync`: `spawn(&self, &SpawnSpec) ->
  Result<Box<dyn PtyHandle>, PtyError>`.
- `PtyHandle: Send`: `read(&mut self, &mut [u8]) ->
  Result<ReadOutcome, PtyError>`, `write(&mut self, &[u8]) ->
  Result<WriteOutcome, PtyError>`, `resize(&mut self, PtySize) ->
  Result<(), PtyError>`, `try_wait() -> Result<Option<ExitInfo>, PtyError>`,
  `wait() -> Result<ExitInfo, PtyError>`, `kill() -> Result<(), PtyError>`.
- `ReadOutcome::{Data(usize), WouldBlock, Eof}`;
  `WriteOutcome::{Written(usize), WouldBlock}`.
- `ExitInfo { code: Option<i32>, signal: Option<i32> }` con `exited(code)`,
  `signaled(signal)` y `success()` (`code == Some(0)`, sin señal).
- `PtySize { rows, cols, pixel_width, pixel_height }` (`u16`); `new(rows, cols)`
  fija píxeles a cero, `with_pixels(w, h)`, `from_cells(CellSize)` satura en
  `u16::MAX`; `Default` es todo ceros.
- `SpawnSpec { program: String, args: Vec<String>, cwd: Option<PathBuf>,
  env: Vec<(String, String)>, clear_env: bool, size: PtySize }`;
  `new(program)` por defecto 24x80 y entorno heredado; constructores `arg`,
  `args`, `cwd`, `env`, `clear_env`, `size`.
- `PtyError::{Io { operation: &'static str, source: io::Error },
  Unsupported(&'static str), Closed}` con `io()`, `unsupported()`, `Display`,
  `Error` y encadenado de fuente.
- `ReplayBackend::{new, push_output, finish, written, resizes, is_killed}`;
  `NullBackend::new`; `UnixBackend::new` (reexportado en la raíz en Unix).

## Contratos de backend

- El descriptor maestro es no bloqueante; `WouldBlock` es un resultado normal,
  nunca un error. Búferes vacíos devuelven `Data(0)`/`Written(0)`.
- En Unix, `read` mapea `Ok(0)` y `EIO` a `Eof` y reintenta `EINTR`; `write`
  mapea `Ok(0)`, `BrokenPipe` y `EIO` a `PtyError::Closed`, reintenta `EINTR` y
  devuelve `Io("write PTY")` en otro caso.
- El arranque Unix crea sesión/grupo de procesos (`setsid`), asigna el esclavo
  como terminal de control (`TIOCSCTTY`), lo duplica en stdin/stdout/stderr,
  limpia close-on-exec, aplica `cwd`/`clear_env`/`env` y cierra esclavos extra.
- `resize` emite `TIOCSWINSZ`; `try_wait`/`wait` mapean código o señal a
  `ExitInfo`; `kill` envía `SIGKILL` al grupo del hijo (ignora `ESRCH`) y luego
  llama a `Child::kill` (ignora `NotFound`).
- Soltar un handle Unix llama a `kill` y cosecha el hijo. Los descriptores usan
  `OwnedFd`/`File`; la propiedad del proceso usa `Child`.
- `ReplayBackend` concatena chunks de salida entre lecturas, devuelve `Eof` al
  vaciarse, registra escrituras y redimensionados, devuelve un exit programado y
  `kill` marca `signal = 9` si no había exit. `NullBackend` descarta escrituras
  e informa EOF inmediato y exit 0 correcto.
- Política `unsafe`: la raíz deniega `unsafe_code` y `unsafe_op_in_unsafe_fn`;
  solo `src/unix/` tiene `#[allow(unsafe_code)]` y cada bloque lleva su
  invariante `// SAFETY:`.

## Planificado / no-objetivos

Los módulos `windows` y `macos` son esqueletos con contratos objetivo
documentados (ConPTY, consola, IME, DPI, portapapeles; Cocoa, accesibilidad, PTY
nativo) pero sin implementación ni `unsafe`. Sin política de shell de login,
argv/entorno no UTF-8, API genérica de señales/control de trabajos, runtime
asíncrono, emulación de terminal ni UI. Los builds Linux nunca compilan los
esqueletos Windows/macOS.
