// SPDX-License-Identifier: GPL-3.0-or-later

use std::hint::black_box;
use std::time::Instant;

use corvnox_platform::{PtyBackend, PtySize, ReplayBackend, SpawnSpec, WriteOutcome};

fn main() {
    let backend = ReplayBackend::new();
    let mut handle = backend
        .spawn(&SpawnSpec::new("bench"))
        .expect("spawn replay");
    let mut buf = [0_u8; 256];
    let runs = 100_000;
    let start = Instant::now();
    for i in 0..runs {
        backend.push_output(b"roundtrip".to_vec());
        let _ = handle.read(&mut buf);
        if let WriteOutcome::Written(_) = handle.write(b"input").expect("write") {}
        handle.resize(PtySize::new(24, 80)).expect("resize");
        if i % 2 == 0 {
            black_box(handle.try_wait().expect("poll"));
        }
    }
    let elapsed = start.elapsed();
    let _ = handle.kill();
    black_box(backend.written().len());
    println!(
        "pty_replay_roundtrip: {runs} ops, {:.2} ms, {:.0} ops/s",
        elapsed.as_secs_f64() * 1000.0,
        runs as f64 / elapsed.as_secs_f64()
    );
}
