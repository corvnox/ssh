// SPDX-License-Identifier: GPL-3.0-or-later

//! Parsed CLI argument representation.

/// One parsed command-line action.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Help,
    List,
    Show(String),
    Check(String),
    Connect {
        profile: String,
        dry_run: bool,
    },
    Exec {
        profile: String,
        remote: Vec<String>,
    },
}
