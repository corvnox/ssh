// SPDX-License-Identifier: GPL-3.0-or-later

//! Reports loader diagnostics without exposing rejected field values.

use crate::profile::Profiles;

/// Prints one warning per skipped or rejected profile file to stderr.
pub(crate) fn warn(profiles: &Profiles) {
    for error in profiles.errors() {
        eprintln!("warning: {error}");
    }
}
