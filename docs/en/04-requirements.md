# corvnox-platform — requirements

## Functional

- Provide OS-neutral `PtyBackend`/`PtyHandle` contracts: non-blocking `read`
  (`Data`, `WouldBlock`, `Eof`), non-blocking `write` (`Written`, `WouldBlock`),
  `resize(PtySize)`, `try_wait`, `wait` and `kill`.
- `SpawnSpec` carries program, arguments, optional working directory,
  environment overrides, environment clearing and initial `PtySize`; builder
  methods produce a value with default size 24x80 and inherited environment.
- `PtySize` stores rows/cols and optional pixel size, converts from
  `corvnox_types::CellSize` with saturation at `u16::MAX`, and implements
  `Default` (zeros), `Hash`, `PartialEq`/`Eq`.
- `ExitInfo` reports `code: Option<i32>` and `signal: Option<i32>`, with
  constructors `exited`/`signaled` and `success()`.
- `UnixBackend` allocates a PTY pair, spawns a child in a new session and
  process group with the slave as controlling terminal and stdio, applies
  working directory and environment, sets initial window size, keeps the master
  non-blocking, maps `EIO`/`BrokenPipe` to EOF/closed, resizes with
  `TIOCSWINSZ`, reaps the child, and kills the process group on `kill`/drop.
- `ReplayBackend` scripts output chunks and exit state and captures writes,
  resizes and kill; `NullBackend` reports immediate EOF and success exit 0.
- Portable `src/pty` contains no OS calls and no `unsafe`; `PtyError` exposes
  typed `Io`, `Unsupported` and `Closed` variants.

## Non-functional

- Single crate `corvnox-platform`; no async runtime; `libc` only for Unix.
- RFMT layout under `src/`: `lib.rs`/`mod.rs` wiring only, one responsibility per
  file, `tests/` matching responsibilities, `benches/` for the replay bench.
- Deterministic replay/null backends for tests; real PTY tests poll with bounded
  timeouts and no network.
- Bilingual EN/ES docs at most 100 lines each with valid relative links.
- GPL-3.0-or-later with SPDX headers in source/test/bench files; docs
  CC-BY-SA-4.0.

## Security

- `unsafe` is denied crate-wide except `src/unix/`, where every block states a
  `SAFETY` invariant; `unsafe_op_in_unsafe_fn` is denied.
- Ownership of descriptors and children is RAII (`OwnedFd`, `File`, `Child`);
  partial spawn failures return errors, dropping handles kills and reaps the
  child, and `kill` ignores `ESRCH`/`NotFound` but reports other errors.
- Child setup duplicates the slave only onto stdio and clears close-on-exec;
  master/slave descriptors are close-on-exec where applicable and the master is
  non-blocking.
- `SpawnSpec` passes program/args directly to `Command` without shell parsing;
  no file contents, terminal bytes or environment are logged by the library.
- The `windows` and `macos` skeletons contain no `unsafe` and no OS calls.

## Compatibility

- Linux and other `cfg(unix)` targets use `UnixBackend`; `windows` and `macos`
  modules are cfg-gated skeletons with no implementation yet.
- Edition 2024, toolchain 1.100.0 pinned, MSRV 1.100; `libc = "0.2"` on Unix;
  `corvnox-types` via local path in staging.
- Pre-1.0 (`0.1.0`) public API; breaking changes may occur before 1.0.
- Real PTY tests require `/bin/sh`, `stty`, `sleep` and writable `/dev/ptmx` +
  `/dev/pts`; platforms lacking them can still run replay/null tests.

## Intentionally not implemented yet

- No Windows ConPTY, Win32 console, IME, DPI or clipboard implementation.
- No macOS Cocoa, accessibility, IME, clipboard, or dedicated Darwin PTY backend;
  macOS still builds the Unix backend.
- No login-shell/integration policy, non-UTF-8 argv/env, generic signal or job
  control beyond `SIGKILL`, terminal state/emulation, or UI integration.
- No repository CI workflow; `deny.toml` exists but is not wired to CI.

## Testing and next steps

- Fourteen integration tests cover replay/null contracts, spawn spec builder and
  cell conversion, Unix cwd/env/clear_env, PTY output after exit, initial and
  post-spawn window size, input roundtrip, kill signal, EOF, missing-program
  errors and empty I/O; the replay bench measures roundtrip throughput.
- Next: real-target smoke tests for the Windows/macOS skeletons once implemented,
  additional spawn failure-path tests, and CI wiring for the documented gates.
