// SPDX-License-Identifier: GPL-3.0-or-later

//! PTY input, resize and empty-operation tests.

use corvnox_platform::UnixBackend;
use corvnox_platform::{PtyBackend, PtySize, ReadOutcome, SpawnSpec, WriteOutcome};

use crate::support::{drain, read_until, write_all};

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
