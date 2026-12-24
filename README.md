# corvnox-platform

OS-neutral PTY contracts plus platform backends for Corvnox Terminal. This
single crate (`corvnox-platform`) ships portable PTY contracts in `src/pty/` and
the real Unix backend in `src/unix/` via `libc`.

## Layout (RFMT)

- `src/pty/{mod,traits,spawn,size,error,replay,null}.rs` — portable contracts
  and deterministic test backends; no OS calls and no `unsafe`.
- `src/unix/{mod,pty,spawn,ioctl}.rs` — Unix backend owning all `unsafe` (each
  block carries a `// SAFETY:` invariant).
- `tests/{backend,spawn_spec,unix_pty}.rs` + `tests/support/` — replay/null
  contracts and real PTY integration tests.

## Build and test

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Dependencies: `corvnox-types` (`../libs/types` in local staging) and `libc = 0.2`
only on Unix; no async runtime. Public re-exports keep `corvnox_platform::*`
short and expose `corvnox_platform::pty` / `corvnox_platform::unix` modules.

## Documentation

Bilingual overview: [`docs/README.md`](docs/README.md),
[English](docs/en/00-index.md), [Español](docs/es/00-index.md).

## License

Code: `GPL-3.0-or-later` (`LICENSE`, `NOTICE`). Docs: `CC-BY-SA-4.0` unless a
file states otherwise.
