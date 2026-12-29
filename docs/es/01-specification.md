# Especificación de corvnox-platform
## Responsabilidades
Ofrecer contratos PTY neutrales, configuración de arranque de procesos y
contratos de materiales de ventana, más PTY Unix, detección Linux de materiales y
adaptadores DWM de Windows. Posee solo el ciclo de vida de descriptores/procesos
y la resolución pura de materiales: sin parser, paneles, estado de terminal, UI
ni runtime asíncrono.
## Diseño de módulos (RFMT)
`src/lib.rs` es solo cableado y reexportaciones explícitas; los `mod.rs` declaran hijos y curan reexportaciones.
| Ruta | Responsabilidad |
|---|---|
| `src/pty/{traits,spawn,size,error,replay,null}.rs` | Contratos PTY portables, `SpawnSpec`, `PtySize`, errores, backends de prueba |
| `src/unix/{pty,spawn,ioctl}.rs` | `UnixBackend`: asignación PTY, arranque del hijo, `TIOCSWINSZ`, `ioctl`/`fcntl` |
| `src/unix/window_material.rs` | Sonda pura de entorno Linux y apply no-op (`cfg(not(macos))`) |
| `src/window_material/types.rs` | `WindowMaterial`, `TransparencyFallback`, `MaterialRequest`, `MaterialResolution` |
| `src/window_material/platform.rs` | `HostPlatform`, `Compositor`, `PlatformInfo`, `current_platform_info` |
| `src/window_material/resolve.rs` | Precedencia de `resolve_material` y despacho OS de `apply_material` |
| `src/window_material/tests.rs` | Pruebas unitarias: ids, peticiones, matriz, fallbacks, blur |
| `src/windows/window_material.rs` | Adaptador de backdrop DWM, solo `cfg(windows)`, FFI `dwmapi` aislada |
| `src/windows/{mod,conpty,console,ime,dpi,clipboard}.rs` | Esqueleto; solo `cfg(windows)`, sin llamadas al SO |
| `src/macos/window_material.rs` | Contrato de vibrancy pendiente; fallback sólido, sin FFI |
| `src/macos/{mod,pty,cocoa,ime,clipboard,accessibility}.rs` | Esqueleto; solo `cfg(target_os = "macos")`, sin llamadas al SO |
## API pública
- `PtyBackend: Send + Sync`: `spawn(&self, &SpawnSpec) ->
  Result<Box<dyn PtyHandle>, PtyError>`. `PtyHandle: Send`: `read`/`write` no
  bloqueantes con `ReadOutcome::{Data(usize), WouldBlock, Eof}` y
  `WriteOutcome::{Written(usize), WouldBlock}`, `resize(PtySize)`, `try_wait()`,
  `wait()`, `kill()`. `ExitInfo { code, signal }` con `exited`/`signaled`/`success()`.
- `PtySize { rows, cols, pixel_width, pixel_height }` (`u16`); `new(rows, cols)`,
  `with_pixels(w, h)`, `from_cells(CellSize)` saturando en `u16::MAX`.
  `SpawnSpec { program, args, cwd, env, clear_env, size }` con `new(program)`
  (24x80, entorno heredado) y constructores `arg`, `args`, `cwd`, `env`,
  `clear_env`, `size`. `PtyError::{Io, Unsupported, Closed}`. `ReplayBackend`,
  `NullBackend`, `UnixBackend` (`crate::unix`).
- `WindowMaterial::{Solid, Transparent, Blur, Acrylic, Mica, Vibrancy}` con
  `as_str()`, `requires_compositor_blur()`, `is_vendor_specific()`; `TransparencyFallback::{Solid, Dim, None}` (por defecto `Solid`).
- `MaterialRequest { requested, blur, respect_reduced_transparency, fallback,
  prefer }`; `new(requested)` usa `blur=false`, respect `true`, fallback `Solid`,
  `prefer=None`; constructores `with_blur`,
  `with_respect_reduced_transparency`, `with_fallback`, `with_prefer`.
  `MaterialResolution { requested, applied, compositor_blur,
  reduced_transparency, fallback_reason, hint }`.
- `HostPlatform::{Linux, Windows, MacOs, Other}`; `Compositor::{Unknown,
  Hyprland, KWin, Mutter, Sway, WaylandGeneric, X11, Dwm, AppKit}` (ambos `as_str`);
  `PlatformInfo` con campos públicos `host`, `compositor`, `compositor_blur`,
  `supports_transparent`, `supports_blur`, `supports_acrylic`, `supports_mica`,
  `supports_vibrancy`, `reduced_transparency`, `hint`, más `windows()`,
  `macos()`, `unavailable(host)`, `supports(material)`.
- `resolve_material(request, platform)`, `apply_material(handle, request, platform)`,
  `current_platform_info()`. Reexportaciones: `detect_linux_material_from_env`
  (Unix no macOS), `WindowsBackdropOptions` / `apply_windows_material_with_options`
  / `set_immersive_dark_mode` (Windows), `MACOS_NATIVE_MATERIAL_BACKEND_AVAILABLE`
  / `supports_native_vibrancy` (macOS).
## Resolución de materiales de ventana
1. `prefer`, si es `Some`, sobrescribe `requested`.
2. Fondo genérico: sin `prefer`, `blur = true` eleva una petición no específica a `Blur`.
3. Transparencia reducida: si se respeta y `platform.reduced_transparency` es
   true, el efecto deseado pasa a `fallback` sin blur, motivo `"reduced-transparency"`.
4. Capacidad: material no soportado usa `Blur` genérico si `blur` está activo, el
   deseado no es ya `Blur` y la plataforma admite `Blur` (`"generic-blur-fallback"`);
   si no, usa el fallback con `"<material>-unsupported"`. `Dim` da `Transparent`
   solo si se soporta, `Solid`/`None` dan `Solid`; `Solid` corta a `Solid`.
5. `compositor_blur` es true solo si `platform.compositor_blur` y el material
   aplicado requiere blur del compositor; `hint` se copia de `platform`.
## Adaptadores de plataforma
- Linux `detect_from_env`: Hyprland (`HYPRLAND_INSTANCE_SIGNATURE` o escritorio
  `HYPRLAND`) y luego KWin (`KDE_FULL_SESSION` o escritorio `KDE`/`PLASMA`/`KWIN`)
  informan `compositor_blur`, `supports_transparent`, `supports_blur` con pistas;
  Mutter (`GNOME`/`UBUNTU`/`MUTTER`), Sway (`SWAYSOCK`/`SWAY`), Wayland genérico
  (`WAYLAND_DISPLAY`/sesión `wayland`) y X11 (`DISPLAY`/sesión `x11`) solo admiten
  transparencia; entorno desconocido es solo sólido. `reduced_transparency` es
  siempre `false`, acrylic/mica/vibrancy false, reglas del compositor intactas;
  `apply_material` de Linux ignora handle y devuelve la resolución pura.
- Windows `PlatformInfo::windows` informa DWM con blur/acrylic/mica y sin
  transparencia simple. `apply_material_with_options` mapea `Blur`/`Acrylic` a
  `DWMSBT_TRANSIENTWINDOW`, `Mica` a `DWMSBT_MAINWINDOW`, extiende el marco para
  blur/acrylic y fija modo oscuro inmersivo opcional; `Transparent`/`Vibrancy`,
  handle nulo o fallo DWM resuelven a sólido con motivo. FFI confinada aquí con
  invariantes `SAFETY`.
- macOS `PlatformInfo::macos` no declara capacidades y devuelve pista de
  pendiente; `apply_material` resuelve no sólidos a sólido con
  `"macos-material-backend-pending"`. Otros objetivos solo llaman a `resolve_material`.
- Política `unsafe`: la raíz deniega `unsafe_code` y `unsafe_op_in_unsafe_fn`;
  solo `src/unix/` y `src/windows/` permiten `unsafe`, con un `// SAFETY:` por
  bloque. El módulo portable `window_material` no tiene ninguno.
## Contratos de backend PTY
- El maestro es no bloqueante; `WouldBlock` es normal; búferes vacíos devuelven
  `Data(0)`/`Written(0)`. En Unix `read` mapea `Ok(0)`/`EIO` a `Eof` y reintenta
  `EINTR`; `write` mapea `Ok(0)`/`BrokenPipe`/`EIO` a `Closed`, reintenta `EINTR`
  y si no devuelve `Io("write PTY")`. El arranque usa `setsid`, `TIOCSCTTY`,
  stdio del esclavo, `cwd`/env y cierra esclavos extra; `resize` emite
  `TIOCSWINSZ`; `kill` envía `SIGKILL` al grupo y luego `Child::kill`; drop cosecha.
- `ReplayBackend` concatena la salida, devuelve `Eof` al vaciarse, registra
  escrituras/redimensionados y `kill` marca `signal = 9` si no había exit;
  `NullBackend` descarta escrituras e informa EOF inmediato y exit 0 correcto.
## Planificado / no-objetivos
`windows` (salvo `window_material`) y `macos` (salvo el contrato de materiales) siguen
esqueletos: sin ConPTY, consola, IME, DPI, portapapeles, Cocoa, accesibilidad ni PTY
Darwin; macOS aún compila el PTY Unix. Sin política de shell de login, argv/entorno no
UTF-8, API genérica de señales/control de trabajos, runtime asíncrono, emulación ni UI.
