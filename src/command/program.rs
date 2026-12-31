// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH program resolution without shell lookup or command interpolation.

use std::ffi::OsString;

use super::error::CommandError;

/// Resolves the SSH binary: `CORVNOX_SSH_BIN` when set, otherwise `ssh`.
///
/// The value is passed verbatim as an executable path/name to `Command`; it is
/// never split or interpreted by a shell.
pub fn ssh_program() -> Result<OsString, CommandError> {
    match std::env::var_os("CORVNOX_SSH_BIN") {
        Some(value) if value.is_empty() => Err(CommandError::InvalidProgram),
        Some(value) => Ok(value),
        None => Ok(OsString::from("ssh")),
    }
}
