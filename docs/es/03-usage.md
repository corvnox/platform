# Uso de corvnox-platform
[English](../en/03-usage.md) | Español
En staging local el crate resuelve `corvnox-types` desde `../libs/types`; adapta
la ruta o usa una fuente git para tu workspace:
```toml
[dependencies]
corvnox-platform = { path = "../platform" }
corvnox-types = { path = "../libs/types" }
```
## Arrancar una PTY Unix real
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
`read` y `write` no bloquean: `WouldBlock` es normal, `Data(n)` trae bytes de
salida, y `EIO` en el maestro Unix se mapea a `ReadOutcome::Eof` o
`PtyError::Closed`. `kill` señala al grupo del hijo; soltar el handle también lo
mata y cosecha.
## Backend de replay determinista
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
`ReplayBackend` expone `written()`, `resizes()` e `is_killed()` para
aserciones; `NullBackend` ofrece un handle inerte para pruebas sin proceso.
`SpawnSpec::new("sh")` usa 24x80 y entorno heredado; los constructores encadenan
y `clear_env()` elimina variables heredadas antes de los pares `env` explícitos.
`PtySize::from_cells(CellSize::new(24, 80))` convierte celdas del kernel.
## Materiales de ventana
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
`resolve_material` es puro y sigue `prefer` -> fondo/`blur` -> transparencia
reducida -> capacidad -> fallback. `apply_material(handle, request, platform)`
despacha al adaptador del SO: Linux devuelve la resolución pura y nunca edita
reglas del compositor, Windows aplica backdrops DWM para un `HWND` crudo y macOS
informa un fallback sólido honesto mientras vibrancy está pendiente.
En Linux la detección es pura sobre un mapa de entorno y se reexporta en la raíz:
```rust
use std::collections::HashMap;
use corvnox_platform::detect_linux_material_from_env;
let env = HashMap::from([("HYPRLAND_INSTANCE_SIGNATURE".to_owned(), "wayland-1".to_owned())]);
let info = detect_linux_material_from_env(&env);
assert!(info.compositor_blur && info.supports_blur && !info.reduced_transparency);
```
Hyprland y KWin informan blur del compositor más una pista; GNOME/Mutter, Sway,
Wayland genérico y X11 solo admiten transparencia; entornos vacíos son solo
sólidos.
## Manejo de errores y límites
- `PtyError::Io { operation, source }` lleva una etiqueta estable de operación;
  `Unsupported` marca características no implementadas y `Closed` un handle muerto.
- El crate posee descriptores e hijos mediante `OwnedFd`/`File`/`Child` (RAII) y
  nunca analiza bytes de terminal, posee estado de pantalla ni abre ventanas.
- `unsafe` existe solo en `src/unix/` y la FFI DWM de
  `src/windows/window_material.rs`; cada bloque tiene su `// SAFETY:`.
- `windows` (salvo el adaptador de materiales) y `macos` son esqueletos; las
  peticiones de materiales macOS siempre caen a sólido hasta que exista el
  backend nativo.
