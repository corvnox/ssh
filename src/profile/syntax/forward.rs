// SPDX-License-Identifier: GPL-3.0-or-later

//! Forwarding endpoint validation for local, remote and dynamic rules.

use super::field_error::FieldError;
use super::port::validate_port_str;
use super::token::has_forbidden_token_char;
use crate::profile::bounds::{MAX_FORWARD_LEN, MAX_FORWARDINGS};
use crate::profile::{ForwardKind, Forwarding};

/// Validates all forwardings and their endpoint syntax.
pub(super) fn validate_forwardings(items: &[Forwarding]) -> Result<(), FieldError> {
    if items.len() > MAX_FORWARDINGS {
        return Err(FieldError::new("forwardings", "contains too many rules"));
    }
    for item in items {
        validate_one(item)?;
    }
    Ok(())
}

fn validate_one(item: &Forwarding) -> Result<(), FieldError> {
    validate_endpoint(&item.bind, "forwardings.bind", true)?;
    match item.kind {
        ForwardKind::Dynamic => {
            if item.target.is_some() {
                return Err(FieldError::new(
                    "forwardings.target",
                    "must be omitted for dynamic forwarding",
                ));
            }
        }
        ForwardKind::Local | ForwardKind::Remote => {
            let Some(target) = &item.target else {
                return Err(FieldError::new(
                    "forwardings.target",
                    "is required for local and remote forwarding",
                ));
            };
            validate_endpoint(target, "forwardings.target", false)?;
        }
    }
    Ok(())
}

fn validate_endpoint(
    raw: &str,
    field: &'static str,
    allow_wildcard: bool,
) -> Result<(), FieldError> {
    if raw.is_empty() || raw.len() > MAX_FORWARD_LEN {
        return Err(FieldError::new(
            field,
            "must be a bounded non-empty endpoint",
        ));
    }
    if raw.starts_with('-') || has_forbidden_token_char(raw) || raw.contains(['@', ',']) {
        return Err(FieldError::new(
            field,
            "contains unsafe endpoint characters",
        ));
    }
    if let Some(inner) = raw.strip_prefix('[') {
        let Some((addr, rest)) = inner.split_once("]:") else {
            return Err(FieldError::new(field, "expected bracketed host:port"));
        };
        if addr.is_empty()
            || !addr
                .chars()
                .all(|c| c.is_ascii_hexdigit() || matches!(c, ':' | '.'))
        {
            return Err(FieldError::new(field, "has an invalid bracketed host"));
        }
        return validate_port_str(rest, field);
    }
    let Some((host, port)) = raw.rsplit_once(':') else {
        return Err(FieldError::new(field, "expected host:port"));
    };
    if host.is_empty() || host.contains(':') || host.starts_with('-') {
        return Err(FieldError::new(field, "has an invalid endpoint host"));
    }
    let host_ok = host.chars().all(|c| {
        c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') || (allow_wildcard && c == '*')
    });
    if !host_ok {
        return Err(FieldError::new(field, "has an invalid endpoint host"));
    }
    validate_port_str(port, field)
}
