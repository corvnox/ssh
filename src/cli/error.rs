// SPDX-License-Identifier: GPL-3.0-or-later

//! CLI error type with stable exit-code mapping.

use std::fmt;

use crate::command::CommandError;
use crate::profile::ProfileError;

/// Errors returned by CLI parsing, profile loading and invocation building.
#[derive(Debug)]
pub enum CliError {
    /// Invalid arguments or command usage (exit code 2).
    Usage(String),
    /// Profile loading or lookup failure (exit code 3).
    Profile(ProfileError),
    /// Profile re-validation or command construction failure (exit code 4).
    Command(CommandError),
    /// Spawning the system SSH binary failed (exit code 5).
    Spawn(std::io::Error),
}

impl CliError {
    /// Returns the process exit code assigned to this error class.
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Usage(_) => 2,
            Self::Profile(_) => 3,
            Self::Command(_) => 4,
            Self::Spawn(_) => 5,
        }
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(message) => write!(f, "{message}"),
            Self::Profile(err) => write!(f, "{err}"),
            Self::Command(err) => write!(f, "{err}"),
            Self::Spawn(err) => write!(f, "failed to start ssh: {err}"),
        }
    }
}

impl std::error::Error for CliError {}

impl From<ProfileError> for CliError {
    fn from(value: ProfileError) -> Self {
        Self::Profile(value)
    }
}

impl From<CommandError> for CliError {
    fn from(value: CommandError) -> Self {
        Self::Command(value)
    }
}
