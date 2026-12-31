// SPDX-License-Identifier: GPL-3.0-or-later

//! Directory-loading orchestration for profiles and duplicate rejection.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use super::super::error::ProfileError;
use super::super::model::Profile;
use super::entry::load_entry;
use super::root::profiles_dir;
use super::scan::toml_entries;
use super::store::Profiles;

/// Loads profiles from the configured directory.
pub fn load_profiles() -> Result<Profiles, ProfileError> {
    let root = profiles_dir()?;
    load_profiles_from(&root)
}

/// Loads profiles from an explicit directory, skipping invalid entries.
pub fn load_profiles_from(root: &Path) -> Result<Profiles, ProfileError> {
    let base = fs::canonicalize(root)
        .map_err(|err| ProfileError::ConfigDirRead(root.to_path_buf(), err))?;
    let files = toml_entries(&base)?;
    let mut accepted: BTreeMap<String, Profile> = BTreeMap::new();
    let mut seen: BTreeMap<String, String> = BTreeMap::new();
    let mut errors = Vec::new();
    let mut conflicted: BTreeSet<String> = BTreeSet::new();
    for path in files {
        match load_entry(&path, &base) {
            Ok(profile) => accept_profile(
                profile,
                &mut accepted,
                &mut seen,
                &mut conflicted,
                &mut errors,
            ),
            Err(err) => errors.push(err),
        }
    }
    Ok(Profiles {
        entries: accepted,
        errors,
    })
}

fn accept_profile(
    profile: Profile,
    accepted: &mut BTreeMap<String, Profile>,
    seen: &mut BTreeMap<String, String>,
    conflicted: &mut BTreeSet<String>,
    errors: &mut Vec<ProfileError>,
) {
    let key = profile.name.to_ascii_lowercase();
    if conflicted.contains(&key) {
        errors.push(ProfileError::DuplicateName(profile.name));
        return;
    }
    if let Some(previous) = seen.remove(&key) {
        accepted.remove(&previous);
        conflicted.insert(key);
        errors.push(ProfileError::DuplicateName(profile.name));
        return;
    }
    seen.insert(key, profile.name.clone());
    accepted.insert(profile.name.clone(), profile);
}
