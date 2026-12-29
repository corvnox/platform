# corvnox-platform

OS-neutral PTY and window-material contracts plus platform backends for Corvnox
Terminal. This single crate (`corvnox-platform`) ships portable PTY contracts in
`src/pty/`, the portable material contract in `src/window_material/`, the real
Unix backend in `src/unix/` via `libc`, a real Windows DWM material adapter, and
a pending macOS vibrancy contract.

## Layout (RFMT)

- `src/pty/{mod,traits,spawn,size,error,replay,null}.rs` — portable contracts
  and deterministic test backends; no OS calls and no `unsafe`.
- `src/window_material/{mod,types,platform,resolve}.rs` (+ `tests.rs`) —
  `WindowMaterial`, `TransparencyFallback`, `MaterialRequest`,
  `MaterialResolution`, `HostPlatform`, `Compositor`, `PlatformInfo`,
  `resolve_material`, `apply_material`, `current_platform_info`; pure data and
  resolution with no OS calls or `unsafe`.
- `src/unix/{mod,pty,spawn,ioctl,window_material}.rs` — Unix PTY owning `unsafe`
  (each block carries `// SAFETY:`), plus the pure Linux env probe
  (`detect_from_env`, re-exported as `detect_linux_material_from_env`) and a
  no-op material apply.
- `src/windows/window_material.rs` — DWM backdrop adapter (`cfg(windows)`),
  isolated `dwmapi` FFI with `SAFETY`; other Windows modules are skeletons.
- `src/macos/window_material.rs` — vibrancy contract pending; non-solid
  requests resolve to an honest solid fallback; other modules are skeletons.
- `tests/{backend,spawn_spec,unix_pty,window_material}.rs` + `tests/support/` —
  replay/null contracts, real PTY and material contract integration tests.

## Window materials

`resolve_material` is pure and follows `prefer` -> background/`blur` -> reduced
transparency -> capability -> fallback. Linux detection reads env: Hyprland and
KWin report compositor-managed blur with a hint; GNOME/Mutter, Sway, generic
Wayland and X11 support transparency only; empty environments are solid only;
`reduced_transparency` is always `false` and compositor rules are never edited.
`apply_material` dispatches per OS: Linux returns the pure resolution, Windows
applies DWM backdrops for a raw `HWND`, macOS reports solid fallback while
vibrancy is pending.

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
