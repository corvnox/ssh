// SPDX-License-Identifier: GPL-3.0-or-later

//! Executing a remote command through a profile.

use std::process::ExitCode;

use super::super::CliError;
use super::launch;
use crate::command::build_exec_invocation;
use crate::profile::Profiles;

/// Appends validated remote command args and spawns the SSH invocation.
pub(crate) fn exec(
    profiles: &Profiles,
    name: &str,
    remote: &[String],
) -> Result<ExitCode, CliError> {
    let profile = profiles.get(name)?;
    let invocation = build_exec_invocation(profile, remote)?;
    launch::launch(&invocation, false)
}
