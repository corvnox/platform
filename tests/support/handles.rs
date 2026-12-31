// SPDX-License-Identifier: GPL-3.0-or-later

//! PTY read/write test adapters.

use std::thread;
use std::time::{Duration, Instant};

use corvnox_platform::{PtyHandle, ReadOutcome, WriteOutcome};

pub fn drain(handle: &mut dyn PtyHandle) -> Vec<u8> {
    let mut output = Vec::new();
    let mut buf = [0_u8; 512];
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        match handle.read(&mut buf).expect("read PTY") {
            ReadOutcome::Data(0) | ReadOutcome::Eof => break,
            ReadOutcome::Data(count) => output.extend_from_slice(&buf[..count]),
            ReadOutcome::WouldBlock => {
                assert!(
                    Instant::now() < deadline,
                    "timed out waiting for PTY output"
                );
                thread::sleep(Duration::from_millis(2));
            }
        }
    }
    output
}

pub fn read_until(handle: &mut dyn PtyHandle, needle: &str) -> String {
    let deadline = Instant::now() + Duration::from_secs(3);
    let mut output = Vec::new();
    let mut buf = [0_u8; 512];
    loop {
        match handle.read(&mut buf).expect("read PTY") {
            ReadOutcome::Data(0) | ReadOutcome::Eof => break,
            ReadOutcome::Data(count) => output.extend_from_slice(&buf[..count]),
            ReadOutcome::WouldBlock => {
                assert!(Instant::now() < deadline, "timed out reading {needle:?}");
                thread::sleep(Duration::from_millis(2));
                continue;
            }
        }
        let text = String::from_utf8_lossy(&output);
        if text.contains(needle) {
            return text.into_owned();
        }
    }
    panic!(
        "PTY closed before {needle:?}: {:?}",
        String::from_utf8_lossy(&output)
    );
}

pub fn write_all(handle: &mut dyn PtyHandle, mut bytes: &[u8]) {
    let deadline = Instant::now() + Duration::from_secs(3);
    while !bytes.is_empty() {
        match handle.write(bytes).expect("write PTY") {
            WriteOutcome::Written(count) => {
                assert!(count > 0, "zero-byte PTY write");
                bytes = &bytes[count..];
            }
            WriteOutcome::WouldBlock => {
                assert!(Instant::now() < deadline, "timed out writing to PTY");
                thread::sleep(Duration::from_millis(2));
            }
        }
    }
}
