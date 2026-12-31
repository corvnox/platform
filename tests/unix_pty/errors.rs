// SPDX-License-Identifier: GPL-3.0-or-later

//! Spawn error mapping tests.

use corvnox_platform::UnixBackend;
use corvnox_platform::{PtyBackend, SpawnSpec};

#[test]
fn missing_program_returns_typed_io_error() {
    let backend = UnixBackend::new();
    let spec = SpawnSpec::new("/definitely/not/a/program");
    let error = match backend.spawn(&spec) {
        Ok(_) => panic!("spawn must fail"),
        Err(error) => error,
    };
    assert!(matches!(
        error,
        corvnox_platform::PtyError::Io {
            operation: "spawn process",
            ..
        }
    ));
}
