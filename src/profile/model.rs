// SPDX-License-Identifier: GPL-3.0-or-later

//! Deserialized profile document.

use serde::Deserialize;

use super::forwarding::Forwarding;

/// A validated connection profile loaded from `~/.config/corvnox/ssh/*.toml`.
///
/// The profile name is derived from the file stem and never read from TOML.
/// Passwords, passphrases and private key material are intentionally absent
/// and rejected as unknown or forbidden fields.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Profile {
    /// Profile name derived from the configuration file stem.
    #[serde(skip)]
    pub name: String,
    /// Remote host name or address.
    pub host: String,
    /// Optional remote user passed with `-l`.
    pub user: Option<String>,
    /// Optional TCP port passed with `-p`; must be `1..=65535`.
    pub port: Option<u16>,
    /// Optional identity file path; relative paths resolve against the profile directory.
    pub identity_file: Option<String>,
    /// Enable SSH agent forwarding with `-A`; off by default.
    pub use_agent: bool,
    /// Optional `-J` proxy jump specification.
    pub jump_host: Option<String>,
    /// TCP forwardings emitted as `-L`, `-R` or `-D`.
    pub forwardings: Vec<Forwarding>,
    /// Optional local working directory validated and applied to the child process.
    pub cwd: Option<String>,
    /// Optional display title for palette and workspace integration.
    pub title: Option<String>,
    /// Optional display color token or hex value.
    pub color: Option<String>,
    /// Optional classification tags.
    pub tags: Vec<String>,
    /// Optional explicit `UserKnownHostsFile` override path.
    pub user_known_hosts_file: Option<String>,
    /// Optional explicit `GlobalKnownHostsFile` override path.
    pub global_known_hosts_file: Option<String>,
    /// Request a remote TTY with `-t`.
    pub request_tty: bool,
}
