// SPDX-License-Identifier: GPL-3.0-or-later

//! Forwarding specification types.

use serde::Deserialize;

/// Direction of a TCP forwarding requested by a profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ForwardKind {
    /// Local forwarding emitted as `-L`.
    Local,
    /// Remote forwarding emitted as `-R`.
    Remote,
    /// Dynamic SOCKS forwarding emitted as `-D`.
    Dynamic,
}

/// A single forwarding rule from a `[[forwardings]]` table.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Forwarding {
    /// Forwarding direction.
    pub kind: ForwardKind,
    /// Bind endpoint as `host:port`; dynamic forwarding uses `-D host:port`.
    pub bind: String,
    /// Target endpoint as `host:port`; required for local/remote, forbidden for dynamic.
    pub target: Option<String>,
}

impl Forwarding {
    /// Returns the option flag (`-L`, `-R` or `-D`) for this forwarding.
    pub fn flag(&self) -> &'static str {
        match self.kind {
            ForwardKind::Local => "-L",
            ForwardKind::Remote => "-R",
            ForwardKind::Dynamic => "-D",
        }
    }
}
