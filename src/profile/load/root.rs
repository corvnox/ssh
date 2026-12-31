// SPDX-License-Identifier: GPL-3.0-or-later

//! Profile directory discovery with environment override.

use std::env;
use std::path::PathBuf;

use super::super::error::ProfileError;

/// Returns the profile directory from `CORVNOX_SSH_CONFIG` or `$HOME`.
///
/// The fallback is `~/.config/corvnox/ssh`. An empty override is rejected.
pub fn profiles_dir() -> Result<PathBuf, ProfileError> {
    if let Some(dir) = env::var_os("CORVNOX_SSH_CONFIG") {
        if dir.is_empty() {
            return Err(ProfileError::ConfigDirUnavailable);
        }
        return Ok(PathBuf::from(dir));
    }
    let home = env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .ok_or(ProfileError::ConfigDirUnavailable)?;
    Ok(PathBuf::from(home)
        .join(".config")
        .join("corvnox")
        .join("ssh"))
}
