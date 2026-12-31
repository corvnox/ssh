// SPDX-License-Identifier: GPL-3.0-or-later

//! Spawning or dry-running a resolved SSH invocation with exit propagation.

use std::process::{ExitCode, ExitStatus};

use super::super::CliError;
use super::super::render;
use crate::command::SshInvocation;
use crate::session;

/// Prints the invocation on dry-run, otherwise spawns it and maps its status.
pub(crate) fn launch(invocation: &SshInvocation, dry_run: bool) -> Result<ExitCode, CliError> {
    if dry_run {
        println!("{}", render::shell_line(invocation));
        return Ok(ExitCode::SUCCESS);
    }
    let status = session::spawn_inherit(invocation).map_err(CliError::Spawn)?;
    Ok(status_code(status))
}

fn status_code(status: ExitStatus) -> ExitCode {
    if let Some(code) = status.code() {
        return ExitCode::from(u8::try_from(code).unwrap_or(1));
    }
    ExitCode::from(signal_code(&status).unwrap_or(1))
}

#[cfg(unix)]
fn signal_code(status: &ExitStatus) -> Option<u8> {
    use std::os::unix::process::ExitStatusExt;
    status
        .signal()
        .and_then(|signal| u8::try_from(128 + signal).ok())
}

#[cfg(not(unix))]
fn signal_code(_status: &ExitStatus) -> Option<u8> {
    None
}
