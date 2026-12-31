// SPDX-License-Identifier: GPL-3.0-or-later

//! Proxy jump (`-J`) validation for comma-separated user@host:port segments.

use super::field_error::FieldError;
use super::host::{validate_host_token, validate_user};
use super::port::validate_port_str;
use super::token::has_forbidden_token_char;
use crate::profile::bounds::MAX_JUMP_LEN;

/// Validates a proxy jump specification without shell or option injection.
pub(super) fn validate_jump(jump: &str) -> Result<(), FieldError> {
    let field = "jump_host";
    if jump.is_empty() || jump.len() > MAX_JUMP_LEN {
        return Err(FieldError::new(field, "must be a bounded non-empty value"));
    }
    if has_forbidden_token_char(jump) {
        return Err(FieldError::new(field, "contains unsafe characters"));
    }
    let segments: Vec<&str> = jump.split(',').collect();
    if segments.len() > 8 {
        return Err(FieldError::new(field, "has too many jump segments"));
    }
    for segment in segments {
        validate_segment(segment, field)?;
    }
    Ok(())
}

fn validate_segment(segment: &str, field: &'static str) -> Result<(), FieldError> {
    if segment.is_empty() || segment.starts_with('-') || segment.len() > 256 {
        return Err(FieldError::new(field, "contains an unsafe segment"));
    }
    let hostport = match segment.split_once('@') {
        Some((user, rest)) => {
            validate_user(user).map_err(|_| FieldError::new(field, "has an invalid user"))?;
            if rest.contains('@') {
                return Err(FieldError::new(field, "has multiple '@' characters"));
            }
            rest
        }
        None => segment,
    };
    if hostport.is_empty() || hostport.starts_with('-') {
        return Err(FieldError::new(field, "has an invalid host"));
    }
    if let Some(inner) = hostport.strip_prefix('[') {
        let Some((addr, rest)) = inner.split_once(']') else {
            return Err(FieldError::new(field, "has malformed brackets"));
        };
        validate_host_token(&format!("[{addr}]"), field)?;
        if rest.is_empty() {
            return Ok(());
        }
        let port = rest
            .strip_prefix(':')
            .ok_or_else(|| FieldError::new(field, "has malformed host:port"))?;
        return validate_port_str(port, field);
    }
    let colons = hostport.matches(':').count();
    if colons > 1 {
        return validate_host_token(hostport, field);
    }
    match hostport.split_once(':') {
        Some((host, port)) => {
            validate_host_token(host, field)?;
            validate_port_str(port, field)
        }
        None => validate_host_token(hostport, field),
    }
}
