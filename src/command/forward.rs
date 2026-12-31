// SPDX-License-Identifier: GPL-3.0-or-later

//! Local, remote and dynamic forwarding arguments.

use std::ffi::OsString;

use crate::profile::{ForwardKind, Profile};

/// Appends `-L`, `-R` or `-D` plus the validated endpoint specification.
pub(super) fn push_forwardings(args: &mut Vec<OsString>, profile: &Profile) {
    for item in &profile.forwardings {
        args.push(OsString::from(item.flag()));
        let spec = match item.kind {
            ForwardKind::Dynamic => item.bind.clone(),
            ForwardKind::Local | ForwardKind::Remote => {
                let Some(target) = &item.target else {
                    continue;
                };
                format!("{}:{target}", item.bind)
            }
        };
        args.push(OsString::from(spec));
    }
}
