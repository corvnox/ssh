// SPDX-License-Identifier: GPL-3.0-or-later

//! Display-oriented profile field validation: title, color and tags.

use super::field_error::FieldError;
use super::token::has_forbidden_display_char;
use crate::profile::bounds::{MAX_COLOR_LEN, MAX_TAG_LEN, MAX_TAGS, MAX_TITLE_LEN};

/// Validates an optional profile display title.
pub(super) fn validate_title(title: &str) -> Result<(), FieldError> {
    let field = "title";
    if title.is_empty() || title.trim().is_empty() {
        return Err(FieldError::new(field, "must not be empty"));
    }
    if title.len() > MAX_TITLE_LEN {
        return Err(FieldError::new(field, "is too long"));
    }
    if has_forbidden_display_char(title) {
        return Err(FieldError::new(
            field,
            "contains control or hidden characters",
        ));
    }
    Ok(())
}

/// Validates an optional color token: `#rgb[a]`/`#rrggbb[aa]` or a safe name.
pub(super) fn validate_color(color: &str) -> Result<(), FieldError> {
    let field = "color";
    if color.is_empty() || color.len() > MAX_COLOR_LEN {
        return Err(FieldError::new(field, "must be a bounded non-empty color"));
    }
    if let Some(hex) = color.strip_prefix('#') {
        let valid_len = matches!(hex.len(), 3 | 4 | 6 | 8);
        if !valid_len || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(FieldError::new(field, "must be a valid hex color"));
        }
        return Ok(());
    }
    let mut chars = color.chars();
    let first_ok = chars.next().is_some_and(|c| c.is_ascii_alphabetic());
    let rest_ok = chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'));
    if !first_ok || !rest_ok {
        return Err(FieldError::new(field, "must be a hex color or safe name"));
    }
    Ok(())
}

/// Validates the profile tag list count and each tag token.
pub(super) fn validate_tags(tags: &[String]) -> Result<(), FieldError> {
    if tags.len() > MAX_TAGS {
        return Err(FieldError::new("tags", "contains too many tags"));
    }
    for tag in tags {
        validate_tag(tag)?;
    }
    Ok(())
}

fn validate_tag(tag: &str) -> Result<(), FieldError> {
    let field = "tags";
    if tag.is_empty() || tag.len() > MAX_TAG_LEN {
        return Err(FieldError::new(field, "contains an invalid tag length"));
    }
    let mut chars = tag.chars();
    let first_ok = chars.next().is_some_and(|c| c.is_ascii_alphanumeric());
    let rest_ok = chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    if !first_ok || !rest_ok {
        return Err(FieldError::new(field, "contains an unsafe tag"));
    }
    Ok(())
}
