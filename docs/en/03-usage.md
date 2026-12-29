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

`ReplayBackend` exposes `written()`, `resizes()` and `is_killed()` for test
assertions; `NullBackend` provides an inert handle for tests that need no
process.

## SpawnSpec defaults

`SpawnSpec::new("sh")` defaults to 24x80 and inherited environment; builder
methods `.args(["-c", "exit 0"]).cwd("/tmp").env("A", "B").clear_env()` chain,
and `PtySize::from_cells(CellSize::new(24, 80))` converts kernel grid cells.
`clear_env()` removes inherited variables before applying explicit `env` pairs.

## Error handling and boundaries

- `PtyError::Io { operation, source }` carries a stable operation label;
  `Unsupported` marks unimplemented target features and `Closed` a dead handle.
- The crate owns descriptors and children via `OwnedFd`/`File`/`Child` (RAII) and
  never parses terminal bytes, owns screen state or opens a window.
- `unsafe` exists only in `src/unix/`, each block with a `// SAFETY:` invariant.
- The `windows` and `macos` modules are compiled only on their targets and are
  currently documentation-only skeletons; no OS calls are implemented there.
