// SPDX-License-Identifier: GPL-3.0-or-later

//! Path validation and relative resolution for identity, known-hosts and cwd.

use std::path::{Component, Path};

use super::field_error::FieldError;
use super::token::has_forbidden_token_char;
use crate::profile::bounds::MAX_PATH_LEN;

/// Validates an identity file path syntax; relative paths are allowed here.
pub(super) fn validate_identity(path: &str) -> Result<(), FieldError> {
    check_path(path, "identity_file", false)
}

/// Validates a known-hosts override path syntax; relative paths are allowed here.
pub(super) fn validate_known_hosts(path: &str, field: &'static str) -> Result<(), FieldError> {
    check_path(path, field, false)
}

/// Validates the local working directory, which must be an absolute path.
pub(super) fn validate_cwd(path: &str) -> Result<(), FieldError> {
    check_path(path, "cwd", true)?;
    require_absolute(path, "cwd")
}

/// Requires an already resolved path to be absolute and normalized.
pub(super) fn require_absolute(path: &str, field: &'static str) -> Result<(), FieldError> {
    if !Path::new(path).is_absolute() {
        return Err(FieldError::new(field, "must be absolute after resolution"));
    }
    Ok(())
}

fn check_path(raw: &str, field: &'static str, dir_mode: bool) -> Result<(), FieldError> {
    if raw.is_empty() || raw.len() > MAX_PATH_LEN {
        return Err(FieldError::new(field, "must be a bounded non-empty path"));
    }
    if raw.starts_with('-') || has_forbidden_token_char(raw) || raw.contains(['%', '\\']) {
        return Err(FieldError::new(field, "contains unsafe path characters"));
    }
    if raw == "/dev/null" || raw.contains("//") {
        return Err(FieldError::new(field, "is not an allowed path"));
    }
    if raw == "." || raw == ".." || raw.contains("/../") || raw.ends_with("/..") {
        return Err(FieldError::new(field, "must not contain parent traversal"));
    }
    if !dir_mode && raw.ends_with('/') {
        return Err(FieldError::new(field, "must reference a file path"));
    }
    if !dir_mode && raw.ends_with("/.") {
        return Err(FieldError::new(field, "must reference a file path"));
    }
    let has_normal = Path::new(raw)
        .components()
        .any(|c| matches!(c, Component::Normal(_)));
    if !has_normal && !(dir_mode && raw == "/") {
        return Err(FieldError::new(field, "must contain a path component"));
    }
    for component in Path::new(raw).components() {
        if matches!(component, Component::ParentDir | Component::Prefix(_)) {
            return Err(FieldError::new(field, "contains an unsafe path component"));
        }
    }
    Ok(())
}

/// Resolves a validated relative path against the profile directory.
pub(super) fn resolve_one(
    raw: &str,
    base: &Path,
    field: &'static str,
) -> Result<String, FieldError> {
    let path = Path::new(raw);
    if path.is_absolute() {
        return Ok(raw.to_string());
    }
    let joined = base.join(path);
    joined
        .to_str()
        .map(str::to_string)
        .ok_or_else(|| FieldError::new(field, "resolved path is not valid UTF-8"))
}
