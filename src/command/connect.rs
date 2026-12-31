// SPDX-License-Identifier: GPL-3.0-or-later

//! User, port and proxy-jump connection arguments.

use std::ffi::OsString;

use crate::profile::Profile;

/// Appends optional `-p`, `-l` and `-J` arguments.
pub(super) fn push_connection(args: &mut Vec<OsString>, profile: &Profile) {
    if let Some(port) = profile.port {
        args.push(OsString::from("-p"));
        args.push(OsString::from(port.to_string()));
    }
    if let Some(user) = &profile.user {
        args.push(OsString::from("-l"));
        args.push(OsString::from(user));
    }
    if let Some(jump) = &profile.jump_host {
        args.push(OsString::from("-J"));
        args.push(OsString::from(jump));
    }
}
