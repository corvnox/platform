# corvnox-platform — overview

English | [Español](../es/00-index.md) · [Docs root](../README.md)

## Purpose

Platform abstraction for Corvnox Terminal PTYs. Portable code depends only on
OS-neutral contracts; platform-specific syscalls live in isolated backend
crates so higher layers (`session`, tools, tests) stay portable.

## Current milestone

First vertical slice, not the full target layout.

- `src/pty/` (`corvnox_platform::pty`): `PtyBackend`, `PtyHandle: Send`,
  `SpawnSpec`, `PtySize`, `PtyError`, `ReadOutcome`, `WriteOutcome`,
  `ExitInfo`, `ReplayBackend`, `NullBackend`. No OS calls, no `unsafe`.
- `src/unix/` (`corvnox_platform::unix`): `UnixBackend` using
  `posix_openpt`/`grantpt`/`unlockpt`/`ptsname_r`, `TIOCSWINSZ`, `setsid`,
  `TIOCSCTTY`, `dup2`, non-blocking master I/O and process-group `SIGKILL`.
- `SpawnSpec` supports program, arguments, working directory, environment
  overrides, environment clearing and initial size.
- Not yet: login-shell/integration policy, non-UTF-8 argv/env, signal/job
  control API, macOS/Windows backends, PTY app matrix automation.
- Single-crate repo: `Cargo.toml`, `src/` and `tests/` at the repository root;
  package name `corvnox-platform`. 14 integration tests.

## Benchmarks

`cargo bench` baseline for `benches/pty_roundtrip.rs` (ReplayBackend, local
run): 18.5M ops/s. Real PTY tests remain separate from the bench.

## Contracts and boundaries

- All filesystem, descriptor and process ownership is RAII (`OwnedFd`,
  `Child`); dropping the handle kills and reaps the child process group.
- The master descriptor is non-blocking; `WouldBlock` is a normal outcome.
- Linux EOF/closed-slave `EIO` maps to `ReadOutcome::Eof`/`PtyError::Closed`.
- `unsafe` is confined to `src/unix/`; every block states a `SAFETY` invariant.
  The portable `src/pty/` module does not use `unsafe`.
- Replay captures writes/resizes and scripts output/exit; Null is inert.

## Build and test

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Dependencies: `corvnox-types` via local path `../libs/types`; `libc` only on
Unix (`src/unix/`). Real PTY tests require `/bin/sh`, commands without
`/bin/true`, `stty`, and a writable `/dev/ptmx` + `/dev/pts`.

## License

- Code: `GPL-3.0-or-later` (`../LICENSE`, `../NOTICE`).
- Documentation: `CC-BY-SA-4.0`; snippets inherit `GPL-3.0-or-later`.
