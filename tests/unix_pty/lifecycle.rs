// SPDX-License-Identifier: GPL-3.0-or-later

//! Spawn and lifecycle integration tests.

use std::thread;
use std::time::{Duration, Instant};

use corvnox_platform::UnixBackend;
use corvnox_platform::{PtyBackend, PtySize, ReadOutcome, SpawnSpec};

use crate::support::drain;

#[test]
fn spawns_child_and_reads_output_after_exit() {
    let backend = UnixBackend::new();
    let spec = SpawnSpec::new("/bin/sh")
        .arg("-c")
        .arg("printf 'hello-pty'")
        .size(PtySize::new(24, 80));
    let mut handle = backend.spawn(&spec).expect("spawn");
    let exit = handle.wait().expect("wait");
    assert!(exit.success(), "unexpected exit: {exit:?}");
    let output = drain(handle.as_mut());
    assert!(
        String::from_utf8_lossy(&output).contains("hello-pty"),
        "output was {output:?}"
    );
}

#[test]
fn applies_initial_window_size() {
    let backend = UnixBackend::new();
    let spec = SpawnSpec::new("/bin/sh")
        .arg("-c")
        .arg("stty size")
        .size(PtySize::new(31, 97));
    let mut handle = backend.spawn(&spec).expect("spawn");
    let exit = handle.wait().expect("wait");
    assert!(exit.success(), "unexpected exit: {exit:?}");
    let output = drain(handle.as_mut());
    let text = String::from_utf8_lossy(&output);
    assert!(text.contains("31 97"), "output was {text:?}");
}

#[test]
fn kill_terminates_running_child() {
    let backend = UnixBackend::new();
    let spec = SpawnSpec::new("/bin/sh")
        .arg("-c")
        .arg("sleep 30")
        .size(PtySize::new(24, 80));
    let mut handle = backend.spawn(&spec).expect("spawn");
    handle.kill().expect("kill");
    let exit = handle.wait().expect("wait");
    assert!(!exit.success());
    assert_eq!(exit.signal, Some(libc::SIGKILL));
}

#[test]
fn read_after_child_exit_is_eof() {
    let backend = UnixBackend::new();
    let spec = SpawnSpec::new("/bin/sh")
        .arg("-c")
        .arg("exit 0")
        .size(PtySize::new(24, 80));
    let mut handle = backend.spawn(&spec).expect("spawn");
    let exit = handle.wait().expect("wait");
    assert!(exit.success());
    let mut buf = [0_u8; 1];
    let deadline = Instant::now() + Duration::from_secs(3);
    let outcome = loop {
        match handle.read(&mut buf).expect("read") {
            ReadOutcome::WouldBlock => {
                assert!(Instant::now() < deadline, "timed out waiting for EOF");
                thread::sleep(Duration::from_millis(2));
            }
            other => break other,
        }
    };
    assert_eq!(outcome, ReadOutcome::Eof);
}
