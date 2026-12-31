// SPDX-License-Identifier: GPL-3.0-or-later

//! Loading one profile file into a validated, path-resolved `Profile`.

use std::ffi::OsStr;
use std::path::Path;

use super::super::error::ProfileError;
use super::super::model::Profile;
use super::super::name;
use super::super::syntax::{FieldError, resolve_paths, validate_loaded, validate_syntax};
use super::parse::parse_profile;
use super::read::read_bounded;

/// Reads, parses, validates and resolves a single profile file.
pub(super) fn load_entry(path: &Path, base: &Path) -> Result<Profile, ProfileError> {
    let file_name = path
        .file_name()
        .and_then(OsStr::to_str)
        .ok_or_else(|| ProfileError::InvalidProfileName(path.to_path_buf()))?;
    let stem = file_name
        .strip_suffix(".toml")
        .ok_or_else(|| ProfileError::InvalidProfileName(path.to_path_buf()))?;
    if !name::is_valid_name(stem) {
        return Err(ProfileError::InvalidProfileName(path.to_path_buf()));
    }
    let text = read_bounded(path)?;
    let mut profile = parse_profile(path, &text)?;
    profile.name = stem.to_string();
    validate_syntax(&profile).map_err(|err| invalid_field(path, err))?;
    resolve_paths(&mut profile, base).map_err(|err| invalid_field(path, err))?;
    validate_loaded(&profile).map_err(|err| invalid_field(path, err))?;
    Ok(profile)
}

fn invalid_field(path: &Path, err: FieldError) -> ProfileError {
    ProfileError::InvalidField(path.to_path_buf(), err.field(), err.reason())
}
