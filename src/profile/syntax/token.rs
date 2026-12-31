// SPDX-License-Identifier: GPL-3.0-or-later

//! Character safety predicates for profile values.

/// Returns true for bidi overrides, zero-width and other hidden format chars.
fn is_hidden_format(c: char) -> bool {
    matches!(
        c,
        '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{206F}'
            | '\u{FEFF}'
    )
}

/// Returns true when a token rejects control, whitespace and hidden format chars.
pub(super) fn has_forbidden_token_char(value: &str) -> bool {
    value
        .chars()
        .any(|c| c.is_control() || c.is_whitespace() || is_hidden_format(c))
}

/// Returns true when a display string rejects control, non-space whitespace
/// and hidden format chars while allowing ordinary spaces.
pub(super) fn has_forbidden_display_char(value: &str) -> bool {
    value
        .chars()
        .any(|c| c.is_control() || is_hidden_format(c) || (c.is_whitespace() && c != ' '))
}
