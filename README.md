# corvnox-platform

OS-neutral PTY contracts plus platform backends for Corvnox Terminal. The first
slice ships `corvnox-pty` (traits, spawn spec, replay/null backends) and
`corvnox-platform-unix` (real Unix PTY via `libc`).

## Layout (RFMT)

- `crates/pty/src/{lib,traits,spawn,size,error,replay,null}.rs` — portable
  contracts and deterministic test backends; `#![forbid(unsafe_code)]`.
- `crates/platform-unix/src/{lib,pty,spawn,ioctl}.rs` — Unix backend owning all
  `unsafe` (each block carries a `// SAFETY:` invariant).
- `crates/pty/tests/` and `crates/platform-unix/tests/` — replay/null contracts
  and real PTY integration tests.

## Build and test

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Dependencies: `corvnox-types` (`../libs/types`) and `libc = 0.2`; no async
runtime, no OS abstraction beyond the Unix backend.

## Documentation

Bilingual overview: [`docs/README.md`](docs/README.md),
[English](docs/en/00-index.md), [Español](docs/es/00-index.md).

## License

Code: `GPL-3.0-or-later` (`LICENSE`, `NOTICE`). Docs: `CC-BY-SA-4.0` unless a
file states otherwise.
