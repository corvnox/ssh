// SPDX-License-Identifier: GPL-3.0-or-later

//! Port number validation shared by profile and endpoint rules.

use super::field_error::FieldError;

/// Validates a numeric port, requiring the range `1..=65535`.
pub(super) fn validate_port_number(port: u16, field: &'static str) -> Result<(), FieldError> {
    if port == 0 {
        return Err(FieldError::new(field, "must be between 1 and 65535"));
    }
    Ok(())
}

/// Validates a decimal port string with no signs, spaces or leading zeroes.
pub(super) fn validate_port_str(raw: &str, field: &'static str) -> Result<(), FieldError> {
    if raw.is_empty() || raw.len() > 5 {
        return Err(FieldError::new(field, "must be a valid port"));
    }
    if !raw.bytes().all(|b| b.is_ascii_digit()) {
        return Err(FieldError::new(field, "must be a valid port"));
    }
    if raw.len() > 1 && raw.starts_with('0') {
        return Err(FieldError::new(field, "must not have leading zeroes"));
    }
    let port: u16 = raw
        .parse()
        .map_err(|_| FieldError::new(field, "must be a valid port"))?;
    validate_port_number(port, field)
}

#[cfg(test)]
mod tests {
    use super::{validate_port_number, validate_port_str};

    #[test]
    fn accepts_valid_ports_and_rejects_bad_ones() {
        assert!(validate_port_str("22", "port").is_ok());
        assert!(validate_port_str("65535", "port").is_ok());
        assert!(validate_port_number(0, "port").is_err());
        assert!(validate_port_str("0", "port").is_err());
        assert!(validate_port_str("022", "port").is_err());
        assert!(validate_port_str("65536", "port").is_err());
        assert!(validate_port_str("+22", "port").is_err());
        assert!(validate_port_str("22 ", "port").is_err());
    }
}
