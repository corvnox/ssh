// SPDX-License-Identifier: GPL-3.0-or-later

//! Listing valid profiles in sorted order.

use crate::profile::Profiles;

/// Prints one `name<TAB>user@host[:port]` line per valid profile.
pub(crate) fn list(profiles: &Profiles) {
    for profile in profiles.iter() {
        let mut endpoint = String::new();
        if let Some(user) = &profile.user {
            endpoint.push_str(user);
            endpoint.push('@');
        }
        endpoint.push_str(&profile.host);
        if let Some(port) = profile.port {
            endpoint.push(':');
            endpoint.push_str(&port.to_string());
        }
        println!("{}\t{endpoint}", profile.name);
    }
}
