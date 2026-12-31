// SPDX-License-Identifier: GPL-3.0-or-later

//! Spawning the resolved system SSH invocation with inherited stdio.

use std::io;
use std::process::{ExitStatus, Stdio};

use crate::command::SshInvocation;

/// Runs the invocation with inherited stdin/stdout/stderr and returns its status.
pub(crate) fn spawn_inherit(invocation: &SshInvocation) -> io::Result<ExitStatus> {
    let mut command = invocation.command();
    command
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());
    command.status()
}
