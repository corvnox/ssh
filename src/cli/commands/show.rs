// SPDX-License-Identifier: GPL-3.0-or-later

//! Showing a single validated profile without secrets.

use super::super::CliError;
use crate::profile::Profiles;

/// Prints profile fields and forwarding rules for the requested profile.
pub(crate) fn show(profiles: &Profiles, name: &str) -> Result<(), CliError> {
    let profile = profiles.get(name)?;
    println!("name: {}", profile.name);
    println!("host: {}", profile.host);
    println!("user: {}", optional(profile.user.as_deref()));
    println!(
        "port: {}",
        profile
            .port
            .map(|port| port.to_string())
            .unwrap_or_else(|| "-".into())
    );
    println!(
        "identity_file: {}",
        optional(profile.identity_file.as_deref())
    );
    println!("use_agent: {}", profile.use_agent);
    println!("jump_host: {}", optional(profile.jump_host.as_deref()));
    println!("cwd: {}", optional(profile.cwd.as_deref()));
    println!("title: {}", optional(profile.title.as_deref()));
    println!("color: {}", optional(profile.color.as_deref()));
    println!("tags: {}", profile.tags.join(","));
    println!("request_tty: {}", profile.request_tty);
    println!(
        "user_known_hosts_file: {}",
        optional(profile.user_known_hosts_file.as_deref())
    );
    println!(
        "global_known_hosts_file: {}",
        optional(profile.global_known_hosts_file.as_deref())
    );
    for item in &profile.forwardings {
        let target = optional(item.target.as_deref());
        println!("forwarding: {} {} -> {target}", item.flag(), item.bind);
    }
    Ok(())
}

fn optional(value: Option<&str>) -> &str {
    value.unwrap_or("-")
}
