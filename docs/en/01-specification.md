# corvnox-platform specification
## Responsibilities
Provide OS-neutral PTY contracts, spawn configuration and window-material
contracts, plus Unix PTY, Linux material detection and Windows DWM adapters. It
owns descriptor/process lifetime and pure material resolution only: no terminal
parsing, panes, terminal state, UI or async runtime.
## Module layout (RFMT)
`src/lib.rs` is entry wiring and explicit re-exports only; `mod.rs` files declare children and curate re-exports.
| Path | Responsibility |
|---|---|
| `src/pty/{traits,spawn,size,error,replay,null}.rs` | Portable PTY contracts, `SpawnSpec`, `PtySize`, errors, test backends |
| `src/unix/{pty,spawn,ioctl}.rs` | `UnixBackend`: PTY allocation, child setup, `TIOCSWINSZ`, `ioctl`/`fcntl` |
| `src/unix/window_material.rs` | Pure Linux env probe and no-op material apply (`cfg(not(macos))`) |
| `src/window_material/types.rs` | `WindowMaterial`, `TransparencyFallback`, `MaterialRequest`, `MaterialResolution` |
| `src/window_material/platform.rs` | `HostPlatform`, `Compositor`, `PlatformInfo`, `current_platform_info` |
| `src/window_material/resolve.rs` | `resolve_material` precedence and `apply_material` OS dispatch |
| `src/window_material/tests.rs` | Unit tests: ids, requests, resolution matrix, fallbacks, blur ownership |
| `src/windows/window_material.rs` | DWM backdrop adapter, `cfg(windows)` only, isolated `dwmapi` FFI |
| `src/windows/{mod,conpty,console,ime,dpi,clipboard}.rs` | Skeleton; `cfg(windows)` only, no OS calls |
| `src/macos/window_material.rs` | Pending vibrancy contract; solid fallback, no FFI |
| `src/macos/{mod,pty,cocoa,ime,clipboard,accessibility}.rs` | Skeleton; `cfg(target_os = "macos")` only, no OS calls |
## Public API
- `PtyBackend: Send + Sync`: `spawn(&self, &SpawnSpec) ->
  Result<Box<dyn PtyHandle>, PtyError>`. `PtyHandle: Send`: non-blocking
  `read`/`write` returning `ReadOutcome::{Data(usize), WouldBlock, Eof}` and
  `WriteOutcome::{Written(usize), WouldBlock}`, `resize(PtySize)`, `try_wait()`,
  `wait()`, `kill()`. `ExitInfo { code, signal }` with `exited`/`signaled`/`success()`.
- `PtySize { rows, cols, pixel_width, pixel_height }` (`u16`); `new(rows, cols)`,
  `with_pixels(w, h)`, `from_cells(CellSize)` saturating at `u16::MAX`.
  `SpawnSpec { program, args, cwd, env, clear_env, size }` with `new(program)`
  (24x80, inherited env) and builders `arg`, `args`, `cwd`, `env`, `clear_env`,
  `size`. `PtyError::{Io, Unsupported, Closed}`. `ReplayBackend`, `NullBackend`,
  `UnixBackend` (`crate::unix`).
- `WindowMaterial::{Solid, Transparent, Blur, Acrylic, Mica, Vibrancy}` with
  `as_str()`, `requires_compositor_blur()`, `is_vendor_specific()`; `TransparencyFallback::{Solid, Dim, None}` (default `Solid`).
- `MaterialRequest { requested, blur, respect_reduced_transparency, fallback,
  prefer }`; `new(requested)` defaults to `blur=false`, respect `true`, fallback
  `Solid`, `prefer=None`; builders `with_blur`,
  `with_respect_reduced_transparency`, `with_fallback`, `with_prefer`.
  `MaterialResolution { requested, applied, compositor_blur,
  reduced_transparency, fallback_reason, hint }`.
- `HostPlatform::{Linux, Windows, MacOs, Other}`; `Compositor::{Unknown,
  Hyprland, KWin, Mutter, Sway, WaylandGeneric, X11, Dwm, AppKit}` (both `as_str`);
  `PlatformInfo` public fields `host`, `compositor`, `compositor_blur`,
  `supports_transparent`, `supports_blur`, `supports_acrylic`, `supports_mica`,
  `supports_vibrancy`, `reduced_transparency`, `hint`, plus `windows()`,
  `macos()`, `unavailable(host)`, `supports(material)`.
- `resolve_material(request, platform)`, `apply_material(handle, request, platform)`,
  `current_platform_info()`. Re-exports: `detect_linux_material_from_env` (Unix
  non-macOS), `WindowsBackdropOptions` / `apply_windows_material_with_options` /
  `set_immersive_dark_mode` (Windows), `MACOS_NATIVE_MATERIAL_BACKEND_AVAILABLE` /
  `supports_native_vibrancy` (macOS).
## Window-material resolution
1. `prefer`, when `Some`, overrides `requested`.
2. Generic background: without `prefer`, `blur = true` upgrades a
   non-vendor-specific request to `Blur`.
3. Reduced transparency: when respected and `platform.reduced_transparency` is
   true, the desired effect becomes `fallback` without blur, reason
   `"reduced-transparency"`.
4. Capability: unsupported material uses generic `Blur` when `blur` is set, the
   desired material is not already `Blur` and the platform supports `Blur`
   (`"generic-blur-fallback"`); otherwise it uses the fallback with
   `"<material>-unsupported"`. `Dim` yields `Transparent` only when supported,
   `Solid`/`None` yield `Solid`; `Solid` short-circuits to `Solid`.
5. `compositor_blur` is true only when `platform.compositor_blur` and applied
   material requires blur; `hint` is copied from `platform`.
## Platform adapters
- Linux `detect_from_env`: Hyprland (`HYPRLAND_INSTANCE_SIGNATURE` or desktop
  `HYPRLAND`) then KWin (`KDE_FULL_SESSION` or desktop `KDE`/`PLASMA`/`KWIN`)
  report `compositor_blur`, `supports_transparent`, `supports_blur` with hints;
  Mutter (`GNOME`/`UBUNTU`/`MUTTER`), Sway (`SWAYSOCK`/`SWAY`), generic Wayland
  (`WAYLAND_DISPLAY`/session `wayland`) and X11 (`DISPLAY`/session `x11`) support
  transparency only; unknown env is solid only. `reduced_transparency` is always
   `false`, acrylic/mica/vibrancy false, rules never edited; Linux `apply_material` is pure.
- Windows `PlatformInfo::windows` reports DWM with blur/acrylic/mica and no plain
  transparency. `apply_material_with_options` maps `Blur`/`Acrylic` to
  `DWMSBT_TRANSIENTWINDOW`, `Mica` to `DWMSBT_MAINWINDOW`, extends the frame for
  blur/acrylic and optionally sets immersive dark mode; `Transparent`/`Vibrancy`,
  null handle or DWM failure resolve to solid with a reason. FFI is confined here
  with `SAFETY` invariants.
- macOS `PlatformInfo::macos` claims no capabilities and returns a pending hint;
  `apply_material` resolves non-solid requests to solid with
  `"macos-material-backend-pending"`. Other targets call `resolve_material` only.
- `unsafe` policy: crate root denies `unsafe_code` and `unsafe_op_in_unsafe_fn`;
  only `src/unix/` and `src/windows/` allow `unsafe`, with a `// SAFETY:`
  invariant per block. Portable `window_material` has none.
## PTY backend contracts
- Master is non-blocking; `WouldBlock` is normal; empty buffers return
  `Data(0)`/`Written(0)`. Unix `read` maps `Ok(0)`/`EIO` to `Eof` and retries
  `EINTR`; `write` maps `Ok(0)`/`BrokenPipe`/`EIO` to `Closed`, retries `EINTR`,
  otherwise `Io("write PTY")`. Spawn uses `setsid`, `TIOCSCTTY`, slave stdio,
  `cwd`/env and closes extra slaves; `resize` issues `TIOCSWINSZ`; `kill` sends
  `SIGKILL` to the group then `Child::kill`; drop kills and reaps.
- `ReplayBackend` concatenates output, returns `Eof` when empty, records writes/
  resizes and `kill` marks `signal = 9` unless scripted. `NullBackend` discards writes,
  reports immediate EOF and success exit 0.
## Planned / non-goals
`windows` (except `window_material`) and `macos` (except the material contract) remain
skeletons: no ConPTY, console, IME, DPI, clipboard, Cocoa, accessibility or Darwin PTY; macOS
still builds the Unix PTY. No login-shell policy, non-UTF-8 argv/env, generic signal API, async runtime, emulation or UI.
