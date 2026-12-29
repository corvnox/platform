# Build and test

## Toolchain and edition

- Toolchain `1.100.0` pinned in `rust-toolchain.toml` (channel only; no
  component/profile list).
- Edition 2024; MSRV `rust-version = "1.100"`; package `corvnox-platform`
  v0.1.0.
- `Cargo.toml` sets `[lints.clippy] all = "warn"`; `src/lib.rs` adds
  `#![deny(unsafe_code)]`, `#![deny(unsafe_op_in_unsafe_fn)]` and
  `#![warn(missing_docs)]`. The `unix` module is the only `#[allow(unsafe_code)]`
  scope.
- Dependencies: `corvnox-types` from local path `../libs/types` (for `CellSize`)
  and `libc = "0.2"` only under `[target.'cfg(unix)'.dependencies]`.
- `Cargo.lock` is committed at the repository root.
- `deny.toml` allows `GPL-3.0-or-later`, `MIT` and `Apache-2.0` (libc),
  ignores private workspace crates, denies multiple versions and yanked
  advisories.

## Layout

- `src/` follows RFMT: portable `pty/` contracts and test backends, portable
  `window_material/` contracts/resolver, Unix backend and Linux material probe
  in `unix/`, Windows DWM material adapter plus skeletons in `windows/`, macOS
  material contract plus skeletons in `macos/`.
- `tests/` has four integration files: `backend.rs`, `spawn_spec.rs`,
  `unix_pty.rs`, `window_material.rs`, plus shared helpers in
  `tests/support/mod.rs`.
- `benches/pty_roundtrip.rs` is a custom-harness (`harness = false`) benchmark.
- `docs/` holds bilingual EN/ES docs plus `docs/README.md`.

## Commands

From the repository root:

```sh
cargo build
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo bench
```

`cargo bench` runs `pty_roundtrip` against `ReplayBackend` and prints `ops/s`; a
local run recorded about 18.5M ops/s (informational, not a gate).

## CI

No `.github/workflows` workflow is present in this repository; the commands
above are the local quality gates. `deny.toml` is configured but not wired to a
CI job.

## Tests

Sixteen integration tests:

- `backend.rs` (4): replay output/input/resize/wait/kill, null backend,
  `SpawnSpec` builder and `PtySize::from_cells` saturation.
- `spawn_spec.rs` (2): Unix `cwd`/environment overrides and `clear_env`.
- `unix_pty.rs` (8): spawn and read output after exit, initial window size via
  `stty size`, input roundtrip, post-spawn resize, `kill` signal, EOF after exit,
  typed spawn error for a missing program, empty-buffer read/write.
- `window_material.rs` (2): public request/resolve/apply round trip across
  `PlatformInfo` and the Linux `detect_linux_material_from_env` re-export.
- Unit tests in `src/window_material/` (14) cover material identifiers and
  predicates, request defaults/builders, the prefer/blur/reduced/capability
  resolution matrix, fallback strategies, blur ownership, honest platform
  descriptions and Linux dispatch; `src/unix/window_material.rs` (12) covers
  Hyprland/KWin/Mutter/Sway/Wayland/X11/unknown env detection, precedence,
  hints, `reduced_transparency = false` and no-op apply.
- Real PTY tests require `/bin/sh`, a `stty` binary, a `sleep` command for the
  kill test, and writable `/dev/ptmx` + `/dev/pts`. Tests poll with short sleeps
  and three-second deadlines.
- `benches/pty_roundtrip.rs` benchmarks replay spawn/read/write/resize/poll/kill;
  it makes no OS calls.

## License headers

Every source, test and bench file starts with
`// SPDX-License-Identifier: GPL-3.0-or-later`. `LICENSE` is the full GNU GPL v3
text; `NOTICE` states the GPL-3.0-or-later grant and the `libc` license note.
Documentation is CC-BY-SA-4.0 unless stated otherwise.
