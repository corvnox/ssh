// SPDX-License-Identifier: GPL-3.0-or-later

//! Errors raised while validating or building `ssh` invocations.

use std::fmt;
use std::path::PathBuf;

/// Errors produced by profile re-validation and argument construction.
#[derive(Debug)]
pub enum CommandError {
    /// A profile field failed validation; no input value is echoed.
    InvalidProfile(&'static str, &'static str),
    /// The configured local working directory does not exist.
    CwdMissing(PathBuf),
    /// The configured local working directory is not a directory.
    CwdNotDirectory(PathBuf),
    /// The configured SSH program override is empty or invalid.
    InvalidProgram,
    /// Remote command arguments are empty, unbounded or contain control chars.
    InvalidRemoteCommand,
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidProfile(field, reason) => {
                write!(f, "invalid profile field `{field}`: {reason}")
            }
            Self::CwdMissing(path) => {
                write!(f, "working directory `{}` does not exist", path.display())
            }
            Self::CwdNotDirectory(path) => {
                write!(
                    f,
                    "working directory `{}` is not a directory",
                    path.display()
                )
            }
            Self::InvalidProgram => write!(f, "SSH program override is invalid"),
            Self::InvalidRemoteCommand => write!(f, "remote command arguments are invalid"),
        }
    }
}

impl std::error::Error for CommandError {}
