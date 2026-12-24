// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use std::thread;
use std::time::{Duration, Instant};

use corvnox_platform::UnixBackend;
use corvnox_platform::{PtyBackend, PtySize, ReadOutcome, SpawnSpec, WriteOutcome};
use support::{drain, read_until, write_all};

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
fn writes_input_to_child_pty() {
    let backend = UnixBackend::new();
    let spec = SpawnSpec::new("/bin/sh")
        .arg("-c")
        .arg("IFS= read -r line; printf 'got:%s\\n' \"$line\"")
        .size(PtySize::new(24, 80));
    let mut handle = backend.spawn(&spec).expect("spawn");
    write_all(handle.as_mut(), b"hola\n");
    let exit = handle.wait().expect("wait");
    assert!(exit.success(), "unexpected exit: {exit:?}");
    let output = drain(handle.as_mut());
    let text = String::from_utf8_lossy(&output);
    assert!(text.contains("got:hola"), "output was {text:?}");
}

#[test]
fn resize_after_spawn_updates_child_fd() {
    let backend = UnixBackend::new();
    let spec = SpawnSpec::new("/bin/sh")
        .arg("-c")
        .arg("printf 'ready\\n'; IFS= read -r _; stty size")
        .size(PtySize::new(24, 80));
    let mut handle = backend.spawn(&spec).expect("spawn");
    let ready = read_until(handle.as_mut(), "ready");
    assert!(ready.contains("ready"), "output was {ready:?}");
    handle.resize(PtySize::new(42, 132)).expect("resize");
    write_all(handle.as_mut(), b"\n");
    let exit = handle.wait().expect("wait");
    assert!(exit.success(), "unexpected exit: {exit:?}");
    let output = drain(handle.as_mut());
    let text = String::from_utf8_lossy(&output);
    assert!(text.contains("42 132"), "output was {text:?}");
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

#[test]
fn empty_write_is_noop() {
    let backend = UnixBackend::new();
    let mut handle = backend
        .spawn(&SpawnSpec::new("/bin/sh").arg("-c").arg("exit 0"))
        .expect("spawn");
    assert_eq!(handle.write(&[]).expect("write"), WriteOutcome::Written(0));
    let exit = handle.wait().expect("wait");
    assert!(exit.success());
    let mut empty = [];
    assert_eq!(handle.read(&mut empty).expect("read"), ReadOutcome::Data(0));
}
