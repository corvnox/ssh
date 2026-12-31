// SPDX-License-Identifier: GPL-3.0-or-later

//! Host, user, proxy jump, display and tag validation rules.

use super::field_error::FieldError;
use super::token::has_forbidden_token_char;
use crate::profile::bounds::{MAX_HOST_LEN, MAX_USER_LEN};

/// Validates a destination host token: name, IPv4, IPv6 or bracketed IPv6.
pub(super) fn validate_host(host: &str) -> Result<(), FieldError> {
    validate_host_token(host, "host")
}

/// Validates a host token under an explicit profile field name.
pub(super) fn validate_host_token(host: &str, field: &'static str) -> Result<(), FieldError> {
    if host.is_empty() {
        return Err(FieldError::new(field, "must not be empty"));
    }
    if host.len() > MAX_HOST_LEN {
        return Err(FieldError::new(field, "is too long"));
    }
    if has_forbidden_token_char(host) || host.starts_with('-') {
        return Err(FieldError::new(field, "contains unsafe characters"));
    }
    if host.starts_with('[') {
        if !host.ends_with(']') || host.len() < 4 {
            return Err(FieldError::new(field, "has malformed brackets"));
        }
        let inner = &host[1..host.len() - 1];
        let ok = inner
            .chars()
            .all(|c| c.is_ascii_hexdigit() || matches!(c, ':' | '.'));
        if !ok {
            return Err(FieldError::new(field, "is not a valid bracketed address"));
        }
        return Ok(());
    }
    if host.contains(['[', ']', '@']) || host == "." || host == ".." {
        return Err(FieldError::new(field, "is not a safe host token"));
    }
    let ok = host
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ':'));
    if !ok {
        return Err(FieldError::new(field, "is not a safe host token"));
    }
    Ok(())
}

/// Validates an SSH user name token.
pub(super) fn validate_user(user: &str) -> Result<(), FieldError> {
    let field = "user";
    if user.is_empty() {
        return Err(FieldError::new(field, "must not be empty"));
    }
    if user.len() > MAX_USER_LEN {
        return Err(FieldError::new(field, "is too long"));
    }
    if user.starts_with('-') || has_forbidden_token_char(user) {
        return Err(FieldError::new(field, "is not a safe user token"));
    }
    let ok = user
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    if !ok {
        return Err(FieldError::new(field, "is not a safe user token"));
    }
    Ok(())
}
