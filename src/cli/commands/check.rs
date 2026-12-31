// SPDX-License-Identifier: GPL-3.0-or-later

//! Printing the resolved strict SSH argv without executing it.

use super::super::CliError;
use super::super::render;
use crate::command::build_invocation;
use crate::profile::Profiles;

/// Validates the profile, builds the invocation and prints its argv line.
pub(crate) fn check(profiles: &Profiles, name: &str) -> Result<(), CliError> {
    let profile = profiles.get(name)?;
    let invocation = build_invocation(profile)?;
    println!("{}", render::shell_line(&invocation));
    Ok(())
}
