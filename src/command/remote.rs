// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded validation of remote command arguments for `exec`.

use super::error::CommandError;
use super::options::{MAX_REMOTE_ARG_LEN, MAX_REMOTE_ARGS};

/// Validates remote command tokens before they are appended after destination.
pub(super) fn validate_remote(remote: &[String]) -> Result<(), CommandError> {
    if remote.is_empty() || remote.len() > MAX_REMOTE_ARGS {
        return Err(CommandError::InvalidRemoteCommand);
    }
    for arg in remote {
        if arg.is_empty() || arg.len() > MAX_REMOTE_ARG_LEN {
            return Err(CommandError::InvalidRemoteCommand);
        }
        if arg.chars().any(char::is_control) {
            return Err(CommandError::InvalidRemoteCommand);
        }
    }
    Ok(())
}
