// SPDX-License-Identifier: GPL-3.0-or-later

//! Child process lifecycle and exit reporting.

use std::io;
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;

use crate::pty::{ExitInfo, PtyError};

use super::handle::UnixPtyHandle;

impl UnixPtyHandle {
    pub(super) fn try_wait_child(&mut self) -> Result<Option<ExitInfo>, PtyError> {
        self.child
            .try_wait()
            .map(|status| status.map(exit_info))
            .map_err(|error| PtyError::io("poll child", error))
    }

    pub(super) fn wait_child(&mut self) -> Result<ExitInfo, PtyError> {
        self.child
            .wait()
            .map(exit_info)
            .map_err(|error| PtyError::io("wait child", error))
    }

    pub(super) fn kill_child(&mut self) -> Result<(), PtyError> {
        if self.try_wait_child()?.is_some() {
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
        let _ = self.kill_child();
        let _ = self.child.wait();
    }
}

fn exit_info(status: ExitStatus) -> ExitInfo {
    ExitInfo {
        code: status.code(),
        signal: status.signal(),
    }
}
