// SPDX-License-Identifier: GPL-3.0-or-later

//! Real Unix PTY backend implementing the portable `corvnox-pty` traits.

use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::process::ExitStatusExt;
use std::process::{Child, ExitStatus};

use corvnox_pty::{
    ExitInfo, PtyBackend, PtyError, PtyHandle, PtySize, ReadOutcome, SpawnSpec, WriteOutcome,
};

use crate::ioctl;
use crate::spawn::{PtyPair, open_pty, spawn_child};

/// Unix PTY backend: Linux/BSD PTY allocation with std process spawning.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct UnixBackend;

impl UnixBackend {
    /// Creates a Unix PTY backend.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl PtyBackend for UnixBackend {
    fn spawn(&self, spec: &SpawnSpec) -> Result<Box<dyn PtyHandle>, PtyError> {
        let pair = open_pty(spec.size)?;
        let child = spawn_child(spec, pair.slave.as_raw_fd())?;
        let PtyPair { master, slave } = pair;
        drop(slave);
        Ok(Box::new(UnixPtyHandle {
            master: File::from(master),
            child,
        }))
    }
}

struct UnixPtyHandle {
    master: File,
    child: Child,
}

impl PtyHandle for UnixPtyHandle {
    fn read(&mut self, buf: &mut [u8]) -> Result<ReadOutcome, PtyError> {
        if buf.is_empty() {
            return Ok(ReadOutcome::Data(0));
        }
        loop {
            match self.master.read(buf) {
                Ok(0) => return Ok(ReadOutcome::Eof),
                Ok(count) => return Ok(ReadOutcome::Data(count)),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    return Ok(ReadOutcome::WouldBlock);
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) if error.raw_os_error() == Some(libc::EIO) => {
                    return Ok(ReadOutcome::Eof);
                }
                Err(error) => return Err(PtyError::io("read PTY", error)),
            }
        }
    }

    fn write(&mut self, bytes: &[u8]) -> Result<WriteOutcome, PtyError> {
        if bytes.is_empty() {
            return Ok(WriteOutcome::Written(0));
        }
        loop {
            match self.master.write(bytes) {
                Ok(0) => return Err(PtyError::Closed),
                Ok(count) => return Ok(WriteOutcome::Written(count)),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    return Ok(WriteOutcome::WouldBlock);
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error)
                    if error.kind() == io::ErrorKind::BrokenPipe
                        || error.raw_os_error() == Some(libc::EIO) =>
                {
                    return Err(PtyError::Closed);
                }
                Err(error) => return Err(PtyError::io("write PTY", error)),
            }
        }
    }

    fn resize(&mut self, size: PtySize) -> Result<(), PtyError> {
        ioctl::set_winsize(self.master.as_raw_fd(), size)
    }

    fn try_wait(&mut self) -> Result<Option<ExitInfo>, PtyError> {
        self.child
            .try_wait()
            .map(|status| status.map(exit_info))
            .map_err(|error| PtyError::io("poll child", error))
    }

    fn wait(&mut self) -> Result<ExitInfo, PtyError> {
        self.child
            .wait()
            .map(exit_info)
            .map_err(|error| PtyError::io("wait child", error))
    }

    fn kill(&mut self) -> Result<(), PtyError> {
        if self.try_wait()?.is_some() {
            return Ok(());
        }
        let Ok(pgid) = libc::pid_t::try_from(self.child.id()) else {
            return Err(PtyError::io(
                "kill process group",
                io::Error::new(io::ErrorKind::InvalidInput, "child PID exceeds pid_t"),
            ));
        };
        // SAFETY: the child is a live session/process-group leader created by
        // `setsid` in `configure_child`; signalling its group reaches the
        // shell's descendants while its PID is still unreaped.
        let result = unsafe { libc::killpg(pgid, libc::SIGKILL) };
        if result < 0 {
            let error = io::Error::last_os_error();
            if error.raw_os_error() != Some(libc::ESRCH) {
                return Err(PtyError::io("kill process group", error));
            }
        }
        match self.child.kill() {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(PtyError::io("kill child", error)),
        }
    }
}

impl Drop for UnixPtyHandle {
    fn drop(&mut self) {
        let _ = self.kill();
        let _ = self.child.wait();
    }
}

fn exit_info(status: ExitStatus) -> ExitInfo {
    ExitInfo {
        code: status.code(),
        signal: status.signal(),
    }
}
