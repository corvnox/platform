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
use corvnox_platform::{
    ExitInfo, PtyBackend, PtySize, ReadOutcome, ReplayBackend, SpawnSpec,
};

let backend = ReplayBackend::new();
backend.push_output(b"hello ".to_vec());
let mut handle = backend
    .spawn(&SpawnSpec::new("demo").arg("--flag").env("TERM", "corvnox"))
    .expect("spawn replay");

let mut buf = [0_u8; 4];
assert_eq!(handle.read(&mut buf).expect("read"), ReadOutcome::Data(4));
assert_eq!(&buf, b"hell");
handle
    .resize(PtySize::new(30, 100).with_pixels(800, 600))
    .expect("resize");
assert_eq!(
    backend.resizes(),
    vec![PtySize::new(30, 100).with_pixels(800, 600)]
);

backend.finish(ExitInfo::exited(7));
assert_eq!(handle.wait().expect("wait"), ExitInfo::exited(7));
```

`ReplayBackend` expone `written()`, `resizes()` e `is_killed()` para
aserciones de prueba; `NullBackend` ofrece un handle inerte para pruebas sin
proceso.

## Valores por defecto de SpawnSpec

`SpawnSpec::new("sh")` usa por defecto 24x80 y entorno heredado; los métodos
`.args(["-c", "exit 0"]).cwd("/tmp").env("A", "B").clear_env()` encadenan, y
`PtySize::from_cells(CellSize::new(24, 80))` convierte celdas del kernel.
`clear_env()` elimina variables heredadas antes de aplicar pares `env` explícitos.

## Manejo de errores y límites

- `PtyError::Io { operation, source }` lleva una etiqueta estable de operación;
  `Unsupported` marca características no implementadas y `Closed` un handle
  muerto.
- El crate posee descriptores e hijos mediante `OwnedFd`/`File`/`Child` (RAII) y
  nunca analiza bytes de terminal, posee estado de pantalla ni abre ventanas.
- `unsafe` existe solo en `src/unix/`, cada bloque con su invariante
  `// SAFETY:`.
- Los módulos `windows` y `macos` se compilan solo en sus objetivos y por ahora
  son esqueletos solo de documentación; no hay llamadas al SO implementadas.
