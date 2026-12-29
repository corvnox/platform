# Compilación y pruebas

## Toolchain y edición

- Toolchain `1.100.0` fijado en `rust-toolchain.toml` (solo canal; sin lista de
  componentes/perfil).
- Edición 2024; MSRV `rust-version = "1.100"`; paquete `corvnox-platform`
  v0.1.0.
- `Cargo.toml` fija `[lints.clippy] all = "warn"`; `src/lib.rs` añade
  `#![deny(unsafe_code)]`, `#![deny(unsafe_op_in_unsafe_fn)]` y
  `#![warn(missing_docs)]`. El módulo `unix` es el único ámbito con
  `#[allow(unsafe_code)]`.
- Dependencias: `corvnox-types` por ruta local `../libs/types` (para `CellSize`)
  y `libc = "0.2"` solo bajo `[target.'cfg(unix)'.dependencies]`.
- `Cargo.lock` se versiona en la raíz del repositorio.
- `deny.toml` permite `GPL-3.0-or-later`, `MIT` y `Apache-2.0` (libc), ignora
  crates privados del workspace, niega versiones duplicadas y avisos yanked.

## Estructura

- `src/` sigue RFMT: contratos portables y backends de prueba en `pty/`,
  contratos/resolutor portables en `window_material/`, backend Unix y sonda de
  materiales Linux en `unix/`, adaptador DWM y esqueletos en `windows/`, contrato
  de materiales y esqueletos en `macos/`.
- `tests/` tiene cuatro archivos de integración: `backend.rs`, `spawn_spec.rs`,
  `unix_pty.rs`, `window_material.rs`, más ayudantes compartidos en
  `tests/support/mod.rs`.
- `benches/pty_roundtrip.rs` es un benchmark con harness propio
  (`harness = false`).
- `docs/` contiene documentación bilingüe EN/ES más `docs/README.md`.

## Comandos

Desde la raíz del repositorio:

```sh
cargo build
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo bench
```

`cargo bench` ejecuta `pty_roundtrip` contra `ReplayBackend` e imprime `ops/s`;
una corrida local registró unos 18,5M ops/s (informativo, no es una barrera).

## CI

No hay workflow `.github/workflows` en este repositorio; los comandos superiores
son las barreras locales de calidad. `deny.toml` está configurado pero no
conectado a un job de CI.

## Pruebas

Dieciséis pruebas de integración:

- `backend.rs` (4): salida/entrada/redimensionado/espera/kill con replay, backend
  null, constructor de `SpawnSpec` y saturación de `PtySize::from_cells`.
- `spawn_spec.rs` (2): sobrescritura de `cwd`/entorno y `clear_env` en Unix.
- `unix_pty.rs` (8): arranque y lectura de salida tras exit, tamaño inicial vía
  `stty size`, ida y vuelta de entrada, redimensionado tras arrancar, señal de
  `kill`, EOF tras exit, error tipado por programa inexistente, lectura/escritura
  con búfer vacío.
- `window_material.rs` (2): ida y vuelta pública de petición/resolución/apply
  entre `PlatformInfo` y la reexportación `detect_linux_material_from_env`.
- Pruebas unitarias en `src/window_material/` (14) cubren identificadores y
  predicados, defaults/constructores, matriz de resolución
  prefer/blur/reducida/capacidad, fallbacks, propiedad del blur, descripciones
  honestas de plataforma y despacho Linux; `src/unix/window_material.rs` (12)
  cubre detección de entorno Hyprland/KWin/Mutter/Sway/Wayland/X11/desconocido,
  precedencia, pistas, `reduced_transparency = false` y apply no-op.
- Las pruebas PTY reales requieren `/bin/sh`, un binario `stty`, un comando
  `sleep` para la prueba de kill y `/dev/ptmx` + `/dev/pts` escribibles. Las
  pruebas sondean con esperas cortas y plazos de tres segundos.
- `benches/pty_roundtrip.rs` mide arranque/lectura/escritura/redimensionado/
  sondeo/kill de replay; no hace llamadas al SO.

## Cabeceras de licencia

Cada archivo fuente, de prueba y benchmark empieza con
`// SPDX-License-Identifier: GPL-3.0-or-later`. `LICENSE` es el texto completo de
GNU GPL v3; `NOTICE` declara la concesión GPL-3.0-or-later y la nota de licencia
de `libc`. La documentación es CC-BY-SA-4.0 salvo que se indique otra cosa.
