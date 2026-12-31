// SPDX-License-Identifier: GPL-3.0-or-later

//! Resolved invocation ready to spawn or print.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Program, argument vector and optional cwd for one strict `ssh` execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SshInvocation {
    pub(crate) program: OsString,
    pub(crate) args: Vec<OsString>,
    pub(crate) cwd: Option<PathBuf>,
}

impl SshInvocation {
    /// Program path or name used for the child process.
    pub fn program(&self) -> &OsStr {
        &self.program
    }

    /// Full argument vector, including strict options, `--` and destination.
    pub fn args(&self) -> &[OsString] {
        &self.args
    }

    /// Validated local working directory for the `ssh` process, if any.
    pub fn cwd(&self) -> Option<&Path> {
        self.cwd.as_deref()
    }

    /// Builds a `Command` with the resolved program, arguments and cwd.
    pub fn command(&self) -> Command {
        let mut command = Command::new(&self.program);
        command.args(&self.args);
        if let Some(cwd) = &self.cwd {
            command.current_dir(cwd);
        }
        command
    }
}
