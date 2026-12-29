# corvnox-platform specification

## Responsibilities

Provide OS-neutral PTY contracts and process-spawn configuration for Corvnox
Terminal, plus a real Unix backend. This crate owns descriptor and process
lifetime only; it does not parse terminal output, manage panes, own terminal
state, implement UI, or provide an async runtime.

## Module layout (RFMT)

`src/lib.rs` is entry wiring and explicit re-exports only; `mod.rs` files
declare children and curate re-exports.

| Path | Responsibility |
|---|---|
| `src/pty/traits.rs` | `PtyBackend`, `PtyHandle`, `ReadOutcome`, `WriteOutcome`, `ExitInfo` |
| `src/pty/spawn.rs` | `SpawnSpec` and builder methods |
| `src/pty/size.rs` | `PtySize` and `from_cells(CellSize)` conversion |
| `src/pty/error.rs` | `PtyError` (`Io`, `Unsupported`, `Closed`) |
| `src/pty/replay.rs` | Deterministic `ReplayBackend` and capture API |
| `src/pty/null.rs` | Inert `NullBackend` |
| `src/unix/pty.rs` | `UnixBackend` and `UnixPtyHandle` implementing the contracts |
| `src/unix/spawn.rs` | PTY allocation (`posix_openpt`/`ptsname_r`) and child setup |
| `src/unix/ioctl.rs` | `TIOCSWINSZ`, `FD_CLOEXEC`, `O_NONBLOCK` wrappers |
| `src/windows/{mod,conpty,console,ime,dpi,clipboard}.rs` | Skeleton; `cfg(windows)` only, no OS calls |
| `src/macos/{mod,pty,cocoa,ime,clipboard,accessibility}.rs` | Skeleton; `cfg(target_os = "macos")` only, no OS calls |

## Public API

- `PtyBackend: Send + Sync`: `spawn(&self, &SpawnSpec) ->
  Result<Box<dyn PtyHandle>, PtyError>`.
- `PtyHandle: Send`: `read(&mut self, &mut [u8]) ->
  Result<ReadOutcome, PtyError>`, `write(&mut self, &[u8]) ->
  Result<WriteOutcome, PtyError>`, `resize(&mut self, PtySize) ->
  Result<(), PtyError>`, `try_wait() -> Result<Option<ExitInfo>, PtyError>`,
  `wait() -> Result<ExitInfo, PtyError>`, `kill() -> Result<(), PtyError>`.
- `ReadOutcome::{Data(usize), WouldBlock, Eof}`;
  `WriteOutcome::{Written(usize), WouldBlock}`.
- `ExitInfo { code: Option<i32>, signal: Option<i32> }` with `exited(code)`,
  `signaled(signal)` and `success()` (`code == Some(0)`, no signal).
- `PtySize { rows, cols, pixel_width, pixel_height }` (`u16`); `new(rows, cols)`
  sets zero pixel size, `with_pixels(w, h)`, `from_cells(CellSize)` saturates at
  `u16::MAX`; `Default` is all zeros.
- `SpawnSpec { program: String, args: Vec<String>, cwd: Option<PathBuf>,
  env: Vec<(String, String)>, clear_env: bool, size: PtySize }`;
  `new(program)` defaults to 24x80 and inherited environment; builder methods
  `arg`, `args`, `cwd`, `env`, `clear_env`, `size`.
- `PtyError::{Io { operation: &'static str, source: io::Error },
  Unsupported(&'static str), Closed}` with `io()`, `unsupported()`,
  `Display`, `Error` and source chaining.
- `ReplayBackend::{new, push_output, finish, written, resizes, is_killed}`;
  `NullBackend::new`; `UnixBackend::new` (re-exported at crate root on Unix).

## Backend contracts

- The master descriptor is non-blocking; `WouldBlock` is a normal outcome, never
  an error. Empty buffers return `Data(0)`/`Written(0)`.
- On Unix, `read` maps `Ok(0)` and `EIO` to `Eof` and retries `EINTR`; `write`
  maps `Ok(0)`, `BrokenPipe` and `EIO` to `PtyError::Closed`, retries `EINTR`,
  and reports `Io("write PTY")` otherwise.
- Unix spawn creates a new session/process group (`setsid`), attaches the slave
  as controlling terminal (`TIOCSCTTY`), duplicates it onto stdin/stdout/stderr,
  clears close-on-exec, applies `cwd`/`clear_env`/`env`, and closes extra slave
  descriptors.
- `resize` issues `TIOCSWINSZ`; `try_wait`/`wait` map exit code or signal into
  `ExitInfo`; `kill` sends `SIGKILL` to the child process group (ignoring
  `ESRCH`) and then calls `Child::kill` (ignoring `NotFound`).
- Dropping a Unix handle calls `kill` and reaps the child. Descriptors use
  `OwnedFd`/`File`; process ownership uses `Child`.
- `ReplayBackend` concatenates queued output chunks across reads, returns `Eof`
  when empty, records writes and resizes, returns a scripted exit, and `kill`
  marks `signal = 9` when no exit was scripted. `NullBackend` discards writes and
  reports immediate EOF and success exit 0.
- `unsafe` policy: crate root denies `unsafe_code` and `unsafe_op_in_unsafe_fn`;
  only `src/unix/` has `#[allow(unsafe_code)]`, and every block carries a
  `// SAFETY:` invariant.

## Planned / non-goals

The `windows` and `macos` modules are skeletons with documented target
contracts (ConPTY, console, IME, DPI, clipboard; Cocoa, accessibility, native
PTY) but no implementation or `unsafe`. No login-shell policy, non-UTF-8
argv/env, generic signal/job-control API, async runtime, terminal emulation or
UI. Linux builds never compile the Windows/macOS skeleton files.
