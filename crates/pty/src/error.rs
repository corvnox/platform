// SPDX-License-Identifier: GPL-3.0-or-later

//! Typed PTY errors without a third-party error crate.

use std::fmt;
use std::io;

/// Error returned by PTY backends and handles.
#[derive(Debug)]
pub enum PtyError {
    /// Operating-system or standard-library I/O failure.
    Io {
        /// Short operation label for diagnostics.
        operation: &'static str,
        /// Underlying error.
        source: io::Error,
    },
    /// Backend or operation is not implemented on this target.
    Unsupported(&'static str),
    /// Handle reached a state where the operation cannot proceed.
    Closed,
}

impl PtyError {
    /// Wraps an I/O error with a stable operation label.
    #[must_use]
    pub fn io(operation: &'static str, source: io::Error) -> Self {
        Self::Io { operation, source }
    }

    /// Creates an unsupported-operation error.
    #[must_use]
    pub const fn unsupported(feature: &'static str) -> Self {
        Self::Unsupported(feature)
    }
}

impl fmt::Display for PtyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { operation, source } => write!(formatter, "{operation}: {source}"),
            Self::Unsupported(feature) => write!(formatter, "unsupported PTY feature: {feature}"),
            Self::Closed => formatter.write_str("PTY handle is closed"),
        }
    }
}

impl std::error::Error for PtyError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Unsupported(_) | Self::Closed => None,
        }
    }
}
