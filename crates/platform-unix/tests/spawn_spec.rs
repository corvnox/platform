// SPDX-License-Identifier: GPL-3.0-or-later

use std::thread;
use std::time::{Duration, Instant};

use corvnox_platform_unix::UnixBackend;
use corvnox_pty::{PtyBackend, PtyHandle, ReadOutcome, SpawnSpec};

fn collect_until_eof(handle: &mut dyn PtyHandle) -> String {
    let deadline = Instant::now() + Duration::from_secs(3);
    let mut output = Vec::new();
    let mut buf = [0_u8; 256];
    loop {
        match handle.read(&mut buf).expect("read PTY") {
            ReadOutcome::Data(0) | ReadOutcome::Eof => break,
            ReadOutcome::Data(count) => {
                output.extend_from_slice(&buf[..count]);
                if String::from_utf8_lossy(&output).contains('\u{1f}') {
                    break;
                }
            }
            ReadOutcome::WouldBlock => {
                assert!(Instant::now() < deadline, "timed out reading PTY");
                thread::sleep(Duration::from_millis(2));
            }
        }
    }
    String::from_utf8_lossy(&output).into_owned()
}

#[test]
fn applies_cwd_and_environment_overrides() {
    let backend = UnixBackend::new();
    let spec = SpawnSpec::new("/bin/sh")
        .arg("-c")
        .arg("printf '%s|%s|' \"$(pwd)\" \"$CORVNOX_TEST\"; printf '\\037'")
        .cwd("/")
        .env("CORVNOX_TEST", "valor");
    let mut handle = backend.spawn(&spec).expect("spawn");
    let exit = handle.wait().expect("wait");
    assert!(exit.success(), "unexpected exit: {exit:?}");
    let output = collect_until_eof(handle.as_mut());
    assert!(output.contains("/|valor|"), "output was {output:?}");
}

#[test]
fn clear_env_removes_inherited_variables() {
    let backend = UnixBackend::new();
    let spec = SpawnSpec::new("/bin/sh")
        .arg("-c")
        .arg("printf '%s:%s|' \"${HOME-unset}\" \"$ONLY\"; printf '\\037'")
        .clear_env()
        .env("ONLY", "yes");
    let mut handle = backend.spawn(&spec).expect("spawn");
    let exit = handle.wait().expect("wait");
    assert!(exit.success(), "unexpected exit: {exit:?}");
    let output = collect_until_eof(handle.as_mut());
    assert!(output.contains("unset:yes|"), "output was {output:?}");
}
