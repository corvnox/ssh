// SPDX-License-Identifier: GPL-3.0-or-later

//! Valid profile collection and diagnostics returned by the loader.

use std::collections::BTreeMap;

use super::super::error::ProfileError;
use super::super::model::Profile;

/// Valid profiles sorted by name plus diagnostics for rejected files.
#[derive(Debug, Default)]
pub struct Profiles {
    pub(super) entries: BTreeMap<String, Profile>,
    pub(super) errors: Vec<ProfileError>,
}

impl Profiles {
    /// Iterates profiles in sorted name order.
    pub fn iter(&self) -> impl Iterator<Item = &Profile> {
        self.entries.values()
    }

    /// Returns the number of valid profiles.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns true when no valid profiles were loaded.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Looks up a profile by exact name or returns a typed not-found error.
    pub fn get(&self, name: &str) -> Result<&Profile, ProfileError> {
        self.entries
            .get(name)
            .ok_or_else(|| ProfileError::NotFound(name.to_string()))
    }

    /// Returns diagnostics for skipped or rejected profile files.
    pub fn errors(&self) -> &[ProfileError] {
        &self.errors
    }
}
