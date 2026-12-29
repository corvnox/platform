# Using corvnox-platform
English | [Español](../es/03-usage.md)
In local staging the crate resolves `corvnox-types` from `../libs/types`; adapt
the path or use a git source for your workspace:
```toml
[dependencies]
corvnox-platform = { path = "../platform" }
corvnox-types = { path = "../libs/types" }
```
## Spawn a real Unix PTY
```rust
use std::time::Duration;
use corvnox_platform::{PtyBackend, PtySize, SpawnSpec, UnixBackend, WriteOutcome};
fn main() -> Result<(), corvnox_platform::PtyError> {
    let backend = UnixBackend::new();
    let spec = SpawnSpec::new("/bin/sh")
        .arg("-c")
        .arg("IFS= read -r line; printf 'got:%s\\n' \"$line\"")
        .cwd("/")
        .env("TERM", "corvnox")
        .size(PtySize::new(24, 80));
    let mut handle = backend.spawn(&spec)?;
    let mut input: &[u8] = b"hola\n";
    while !input.is_empty() {
        match handle.write(input)? {
            WriteOutcome::Written(count) => input = &input[count..],
            WriteOutcome::WouldBlock => std::thread::sleep(Duration::from_millis(2)),
        }
    }
    let exit = handle.wait()?;
    println!("exit={exit:?}");
    Ok(())
}
```
`read` and `write` are non-blocking: `WouldBlock` is normal, `Data(n)` carries
output bytes, and `EIO` on the Unix master maps to `ReadOutcome::Eof` or
`PtyError::Closed`. `kill` signals the child process group; dropping the handle
also kills and reaps it.
## Deterministic replay backend
```rust
use corvnox_platform::{ExitInfo, PtyBackend, PtySize, ReadOutcome, ReplayBackend, SpawnSpec};
let backend = ReplayBackend::new();
backend.push_output(b"hello ".to_vec());
let mut handle = backend
    .spawn(&SpawnSpec::new("demo").arg("--flag").env("TERM", "corvnox"))
    .expect("spawn replay");
let mut buf = [0_u8; 4];
assert_eq!(handle.read(&mut buf).expect("read"), ReadOutcome::Data(4));
assert_eq!(&buf, b"hell");
let size = PtySize::new(30, 100).with_pixels(800, 600);
handle.resize(size).expect("resize");
assert_eq!(backend.resizes(), vec![size]);
backend.finish(ExitInfo::exited(7));
assert_eq!(handle.wait().expect("wait"), ExitInfo::exited(7));
```
`ReplayBackend` exposes `written()`, `resizes()` and `is_killed()` for test
assertions; `NullBackend` provides an inert handle for tests that need no
process. `SpawnSpec::new("sh")` defaults to 24x80 and inherited environment;
builders chain and `clear_env()` removes inherited variables before explicit
`env` pairs. `PtySize::from_cells(CellSize::new(24, 80))` converts kernel cells.
## Window materials
```rust
use corvnox_platform::window_material::{
    MaterialRequest, TransparencyFallback, WindowMaterial, current_platform_info, resolve_material,
};
let platform = current_platform_info();
let request = MaterialRequest::new(WindowMaterial::Mica)
    .with_blur(true)
    .with_respect_reduced_transparency(true)
    .with_fallback(TransparencyFallback::Dim);
let resolution = resolve_material(request, platform);
println!("applied={} blur={} reason={:?} hint={:?}", resolution.applied.as_str(),
    resolution.compositor_blur, resolution.fallback_reason, resolution.hint);
```
`resolve_material` is pure and follows `prefer` -> background/`blur` -> reduced
transparency -> capability -> fallback. `apply_material(handle, request,
platform)` dispatches to the OS adapter: Linux returns the pure resolution and
never edits compositor rules, Windows applies DWM backdrops for a raw `HWND`,
and macOS reports an honest solid fallback while vibrancy is pending.
On Linux, detection is pure over an environment map and re-exported at the root:
```rust
use std::collections::HashMap;
use corvnox_platform::detect_linux_material_from_env;
let env = HashMap::from([("HYPRLAND_INSTANCE_SIGNATURE".to_owned(), "wayland-1".to_owned())]);
let info = detect_linux_material_from_env(&env);
assert!(info.compositor_blur && info.supports_blur && !info.reduced_transparency);
```
Hyprland and KWin report compositor-managed blur plus a hint; GNOME/Mutter,
Sway, generic Wayland and X11 support transparency only; empty environments are
solid only.
## Error handling and boundaries
- `PtyError::Io { operation, source }` carries a stable operation label;
  `Unsupported` marks unimplemented target features and `Closed` a dead handle.
- The crate owns descriptors and children via `OwnedFd`/`File`/`Child` (RAII) and
  never parses terminal bytes, owns screen state or opens a window.
- `unsafe` exists only in `src/unix/` and the Windows DWM FFI in
  `src/windows/window_material.rs`, each block with a `// SAFETY:` invariant.
- `windows` (except the material adapter) and `macos` are skeletons; macOS
  material requests always fall back to solid until the native backend exists.
