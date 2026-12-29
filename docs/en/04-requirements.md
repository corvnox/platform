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
- Provide the pure `window_material` contract: `WindowMaterial`, fallback,
  request/resolution, `HostPlatform`, `Compositor`, `PlatformInfo`,
  `resolve_material`, `apply_material`, `current_platform_info`. Resolution order
  is `prefer` -> background/`blur` -> reduced transparency -> capability ->
  fallback; `compositor_blur` only when the compositor owns blur; `hint` carries
  guidance; fallbacks report a static reason.
- Linux material detection is a pure env probe (Hyprland/KWin report
  compositor-managed blur with a hint; GNOME/Mutter, Sway, generic Wayland and
  X11 report transparency only; unknown env is solid only), never edits
  compositor rules, and always reports `reduced_transparency = false`.
  `apply_material` on Linux ignores the handle and returns the pure resolution.
- Windows implements the DWM backdrop adapter (`cfg(windows)`): Blur/Acrylic map
  to transient, Mica to main-window backdrop, frame extension for blur/acrylic,
  optional immersive dark mode; unsupported modes, null handles and DWM failures
  resolve to solid with a reason. macOS keeps the vibrancy contract pending and
  resolves non-solid requests honestly to solid.

## Non-functional
- Single crate `corvnox-platform`; no async runtime; `libc` only for Unix.
- Portable `window_material` helpers take injected data (`PlatformInfo`, env map)
  and perform no OS calls or `unsafe`.
- RFMT layout under `src/`: `lib.rs`/`mod.rs` wiring only, one responsibility per
  file, `tests/` matching responsibilities, `benches/` for the replay bench.
- Deterministic replay/null backends for tests; real PTY tests poll with bounded
  timeouts and no network.
- Bilingual EN/ES docs at most 100 lines each with valid relative links.
- GPL-3.0-or-later with SPDX headers in source/test/bench files; docs
  CC-BY-SA-4.0.

## Security
- `unsafe` is denied crate-wide except `src/unix/` and the Windows DWM FFI in
  `src/windows/window_material.rs`; every block states a `SAFETY` invariant and
  `unsafe_op_in_unsafe_fn` is denied.
- Ownership of descriptors and children is RAII (`OwnedFd`, `File`, `Child`);
  partial spawn failures return errors, dropping handles kills and reaps the
  child, and `kill` ignores `ESRCH`/`NotFound` but reports other errors.
- Child setup duplicates the slave only onto stdio and clears close-on-exec;
  master/slave descriptors are close-on-exec where applicable and the master is
  non-blocking.
- `SpawnSpec` passes program/args directly to `Command` without shell parsing;
  no file contents, terminal bytes or environment are logged by the library.
- Windows DWM calls validate handles before FFI, only use reviewed `dwmapi`
  entry points, and fall back to solid on failure; remaining Windows/macOS
  skeletons contain no `unsafe` and no OS calls. Material apply never panics.

## Compatibility
- Linux and other `cfg(unix)` targets use `UnixBackend`; the Windows module is
  cfg-gated with a real DWM material adapter and skeleton PTY/UI modules; macOS
  is cfg-gated with a pending material contract and skeletons. Linux builds
  never compile Windows/macOS files.
- Edition 2024, toolchain 1.100.0 pinned, MSRV 1.100; `libc = "0.2"` on Unix;
  `corvnox-types` via local path in staging.
- Pre-1.0 (`0.1.0`) public API; breaking changes may occur before 1.0.
- Real PTY tests require `/bin/sh`, `stty`, `sleep` and writable `/dev/ptmx` +
  `/dev/pts`; platforms lacking them can still run replay/null tests.

## Intentionally not implemented yet
- No Windows ConPTY, Win32 console, IME, DPI or clipboard implementation
  (window materials only).
- No macOS Cocoa, accessibility, IME, clipboard, native vibrancy backend or
  dedicated Darwin PTY backend; macOS still builds the Unix backend and reports
  solid material fallback.
- No login-shell/integration policy, non-UTF-8 argv/env, generic signal or job
  control beyond `SIGKILL`, terminal state/emulation, or UI integration.
- No repository CI workflow; `deny.toml` exists but is not wired to CI.

## Testing and next steps
- Sixteen integration tests cover replay/null contracts, spawn spec builder and
  cell conversion, Unix cwd/env/clear_env, PTY output after exit, initial and
  post-spawn window size, input roundtrip, kill signal, EOF, missing-program
  errors, empty I/O and the window-material public round trip; 26 unit tests
  cover material resolution and Linux env detection; the replay bench measures
  roundtrip throughput.
- Next: macOS/Windows material smoke tests on real targets, additional spawn
  failure-path tests, and CI wiring for the documented gates.
