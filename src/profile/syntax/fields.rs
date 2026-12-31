// SPDX-License-Identifier: GPL-3.0-or-later

//! Profile-level validation orchestration and path resolution.

use std::path::Path;

use super::display::{validate_color, validate_tags, validate_title};
use super::field_error::FieldError;
use super::forward::validate_forwardings;
use super::host::{validate_host, validate_user};
use super::jump::validate_jump;
use super::path::validate_known_hosts;
use super::path::{require_absolute, resolve_one, validate_cwd, validate_identity};
use super::port::validate_port_number;
use crate::profile::Profile;

/// Validates field syntax before relative paths are resolved.
pub(crate) fn validate_syntax(profile: &Profile) -> Result<(), FieldError> {
    validate_host(&profile.host)?;
    if let Some(user) = &profile.user {
        validate_user(user)?;
    }
    if let Some(port) = profile.port {
        validate_port_number(port, "port")?;
    }
    if let Some(path) = &profile.identity_file {
        validate_identity(path)?;
    }
    if let Some(jump) = &profile.jump_host {
        validate_jump(jump)?;
    }
    validate_forwardings(&profile.forwardings)?;
    if let Some(cwd) = &profile.cwd {
        validate_cwd(cwd)?;
    }
    if let Some(title) = &profile.title {
        validate_title(title)?;
    }
    if let Some(color) = &profile.color {
        validate_color(color)?;
    }
    validate_tags(&profile.tags)?;
    if let Some(path) = &profile.user_known_hosts_file {
        validate_known_hosts(path, "user_known_hosts_file")?;
    }
    if let Some(path) = &profile.global_known_hosts_file {
        validate_known_hosts(path, "global_known_hosts_file")?;
    }
    Ok(())
}

/// Resolves relative identity and known-hosts paths against the profile directory.
pub(crate) fn resolve_paths(profile: &mut Profile, base: &Path) -> Result<(), FieldError> {
    if let Some(path) = &profile.identity_file {
        profile.identity_file = Some(resolve_one(path, base, "identity_file")?);
    }
    if let Some(path) = &profile.user_known_hosts_file {
        profile.user_known_hosts_file = Some(resolve_one(path, base, "user_known_hosts_file")?);
    }
    if let Some(path) = &profile.global_known_hosts_file {
        profile.global_known_hosts_file = Some(resolve_one(path, base, "global_known_hosts_file")?);
    }
    Ok(())
}

/// Validates a loaded profile whose paths must already be absolute.
pub(crate) fn validate_loaded(profile: &Profile) -> Result<(), FieldError> {
    validate_syntax(profile)?;
    if let Some(path) = &profile.identity_file {
        require_absolute(path, "identity_file")?;
    }
    if let Some(path) = &profile.user_known_hosts_file {
        require_absolute(path, "user_known_hosts_file")?;
    }
    if let Some(path) = &profile.global_known_hosts_file {
        require_absolute(path, "global_known_hosts_file")?;
    }
    Ok(())
}
