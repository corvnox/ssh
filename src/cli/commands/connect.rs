// SPDX-License-Identifier: GPL-3.0-or-later

//! Connecting to a profile and propagating the SSH exit status.

use std::process::ExitCode;

use super::super::CliError;
use super::launch;
use crate::command::build_invocation;
use crate::profile::Profiles;

/// Builds the strict invocation and launches it (or prints it on dry-run).
pub(crate) fn connect(
    profiles: &Profiles,
    name: &str,
    dry_run: bool,
) -> Result<ExitCode, CliError> {
    let profile = profiles.get(name)?;
    let invocation = build_invocation(profile)?;
    launch::launch(&invocation, dry_run)
}
