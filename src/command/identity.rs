// SPDX-License-Identifier: GPL-3.0-or-later

//! Identity file and agent forwarding arguments.

use std::ffi::OsString;

use crate::profile::Profile;

/// Appends `-i` for an identity file and `-A` only when agent forwarding is enabled.
pub(super) fn push_identity(args: &mut Vec<OsString>, profile: &Profile) {
    if let Some(path) = &profile.identity_file {
        args.push(OsString::from("-i"));
        args.push(OsString::from(path));
    }
    if profile.use_agent {
        args.push(OsString::from("-A"));
    }
}
