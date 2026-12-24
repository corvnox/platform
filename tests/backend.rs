// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_platform::{
    ExitInfo, NullBackend, PtyBackend, PtySize, ReadOutcome, ReplayBackend, SpawnSpec, WriteOutcome,
};
use corvnox_types::CellSize;

#[test]
fn replay_streams_output_and_captures_input() {
    let backend = ReplayBackend::new();
    backend.push_output(b"hello ".to_vec());
    backend.push_output(b"world".to_vec());
    let spec = SpawnSpec::new("demo").arg("--flag").env("TERM", "corvnox");
    let mut handle = backend.spawn(&spec).expect("spawn replay");

    let mut buf = [0_u8; 4];
    assert_eq!(handle.read(&mut buf).expect("read"), ReadOutcome::Data(4));
    assert_eq!(&buf, b"hell");
    assert_eq!(handle.read(&mut buf).expect("read"), ReadOutcome::Data(4));
    assert_eq!(&buf, b"o wo");
    assert_eq!(handle.read(&mut buf).expect("read"), ReadOutcome::Data(3));
    assert_eq!(&buf[..3], b"rld");
    assert_eq!(handle.read(&mut buf).expect("read"), ReadOutcome::Eof);

    assert_eq!(
        handle.write(b"abc").expect("write"),
        WriteOutcome::Written(3)
    );
    assert_eq!(backend.written(), b"abc");

    let size = PtySize::new(30, 100).with_pixels(800, 600);
    handle.resize(size).expect("resize");
    assert_eq!(backend.resizes(), vec![size]);
    assert_eq!(handle.try_wait().expect("try_wait"), None);
    backend.finish(ExitInfo::exited(7));
    assert_eq!(handle.wait().expect("wait"), ExitInfo::exited(7));
}

#[test]
fn replay_kill_marks_signal_exit() {
    let backend = ReplayBackend::new();
    let mut handle = backend.spawn(&SpawnSpec::new("demo")).expect("spawn");
    handle.kill().expect("kill");
    assert!(backend.is_killed());
    let exit = handle.try_wait().expect("try_wait").expect("exit");
    assert_eq!(exit, ExitInfo::signaled(9));
    assert!(!exit.success());
}

#[test]
fn null_backend_is_inert() {
    let backend = NullBackend::new();
    let mut handle = backend.spawn(&SpawnSpec::new("demo")).expect("spawn");
    let mut buf = [0_u8; 8];
    assert_eq!(handle.read(&mut buf).expect("read"), ReadOutcome::Eof);
    assert_eq!(
        handle.write(b"ignored").expect("write"),
        WriteOutcome::Written(7)
    );
    assert!(handle.wait().expect("wait").success());
}

#[test]
fn spec_builder_and_cell_conversion() {
    let spec = SpawnSpec::new("sh")
        .args(["-c", "exit 0"])
        .cwd("/tmp")
        .env("A", "B")
        .clear_env()
        .size(PtySize::from_cells(CellSize::new(24, 80)));
    assert_eq!(spec.program, "sh");
    assert_eq!(spec.args, ["-c", "exit 0"]);
    assert_eq!(spec.cwd.as_deref(), Some(std::path::Path::new("/tmp")));
    assert_eq!(spec.env, [("A".to_owned(), "B".to_owned())]);
    assert!(spec.clear_env);
    assert_eq!(spec.size, PtySize::new(24, 80));
    assert_eq!(
        PtySize::from_cells(CellSize::new(usize::MAX, 7)),
        PtySize::new(u16::MAX, 7)
    );
}
