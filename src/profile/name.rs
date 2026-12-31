// SPDX-License-Identifier: GPL-3.0-or-later

//! Profile name validation derived from configuration file stems.

use super::bounds::MAX_NAME_LEN;

/// Returns whether a file stem is a safe profile name.
pub(super) fn is_valid_name(name: &str) -> bool {
    if name.is_empty() || name.len() > MAX_NAME_LEN {
        return false;
    }
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !first.is_ascii_alphanumeric() {
        return false;
    }
    chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}
