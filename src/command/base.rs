// SPDX-License-Identifier: GPL-3.0-or-later

//! Strict host-key, timeout, keepalive and known-hosts arguments.

use std::ffi::OsString;

use super::options::{CONNECT_TIMEOUT_SECS, SERVER_ALIVE_COUNT_MAX, SERVER_ALIVE_INTERVAL_SECS};
use crate::profile::Profile;

/// Appends mandatory strict host-key options and optional known-hosts overrides.
pub(super) fn push_base(args: &mut Vec<OsString>, profile: &Profile) {
    push_option(args, "StrictHostKeyChecking=yes");
    push_option(args, &format!("ConnectTimeout={CONNECT_TIMEOUT_SECS}"));
    push_option(
        args,
        &format!("ServerAliveInterval={SERVER_ALIVE_INTERVAL_SECS}"),
    );
    push_option(
        args,
        &format!("ServerAliveCountMax={SERVER_ALIVE_COUNT_MAX}"),
    );
    if !profile.use_agent {
        push_option(args, "ForwardAgent=no");
    }
    if let Some(path) = &profile.user_known_hosts_file {
        push_option(args, &format!("UserKnownHostsFile={path}"));
    }
    if let Some(path) = &profile.global_known_hosts_file {
        push_option(args, &format!("GlobalKnownHostsFile={path}"));
    }
}

fn push_option(args: &mut Vec<OsString>, value: &str) {
    args.push(OsString::from("-o"));
    args.push(OsString::from(value));
}
