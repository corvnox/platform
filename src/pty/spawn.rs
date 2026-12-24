// SPDX-License-Identifier: GPL-3.0-or-later

//! Process spawn specification shared by all PTY backends.

use std::path::PathBuf;

use super::PtySize;

/// Portable request to spawn a process attached to a new PTY.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpawnSpec {
    /// Program name or path resolved by the backend.
    pub program: String,
    /// Program arguments excluding `argv[0]`.
    pub args: Vec<String>,
    /// Optional working directory.
    pub cwd: Option<PathBuf>,
    /// Environment overrides applied after inheritance (or after clearing).
    pub env: Vec<(String, String)>,
    /// Whether to clear the inherited environment before applying overrides.
    pub clear_env: bool,
    /// Initial terminal dimensions.
    pub size: PtySize,
}

impl SpawnSpec {
    /// Creates a spec with default size 24x80 and inherited environment.
    #[must_use]
    pub fn new(program: impl Into<String>) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
            cwd: None,
            env: Vec::new(),
            clear_env: false,
            size: PtySize::new(24, 80),
        }
    }

    /// Appends one argument.
    #[must_use]
    pub fn arg(mut self, arg: impl Into<String>) -> Self {
        self.args.push(arg.into());
        self
    }

    /// Appends several arguments.
    #[must_use]
    pub fn args<I, S>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.args.extend(args.into_iter().map(Into::into));
        self
    }

    /// Sets the working directory.
    #[must_use]
    pub fn cwd(mut self, cwd: impl Into<PathBuf>) -> Self {
        self.cwd = Some(cwd.into());
        self
    }

    /// Adds an environment override.
    #[must_use]
    pub fn env(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.env.push((key.into(), value.into()));
        self
    }

    /// Clears the inherited environment before applying overrides.
    #[must_use]
    pub fn clear_env(mut self) -> Self {
        self.clear_env = true;
        self
    }

    /// Sets the initial terminal size.
    #[must_use]
    pub fn size(mut self, size: PtySize) -> Self {
        self.size = size;
        self
    }
}
