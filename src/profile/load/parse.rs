// SPDX-License-Identifier: GPL-3.0-or-later

//! TOML parsing with forbidden secret-field screening and sanitized errors.

use std::path::Path;

use super::super::error::ProfileError;
use super::super::model::Profile;

/// Parses one profile document, rejecting secret-bearing field names first.
pub(super) fn parse_profile(path: &Path, text: &str) -> Result<Profile, ProfileError> {
    let table: toml::Table = toml::from_str(text).map_err(|err| toml_error(path, &err))?;
    for key in table.keys() {
        if is_forbidden_field(key) {
            return Err(ProfileError::ForbiddenField(
                path.to_path_buf(),
                key.clone(),
            ));
        }
    }
    toml::from_str::<Profile>(text).map_err(|err| toml_error(path, &err))
}

fn toml_error(path: &Path, err: &toml::de::Error) -> ProfileError {
    ProfileError::InvalidToml(path.to_path_buf(), err.message().to_string())
}

fn is_forbidden_field(key: &str) -> bool {
    let normalized: String = key
        .chars()
        .filter(|c| !matches!(c, '_' | '-'))
        .flat_map(char::to_lowercase)
        .collect();
    matches!(
        normalized.as_str(),
        "password"
            | "passwd"
            | "passphrase"
            | "secret"
            | "secrets"
            | "privatekey"
            | "token"
            | "askpass"
    )
}

#[cfg(test)]
mod tests {
    use super::is_forbidden_field;

    #[test]
    fn screens_secret_bearing_field_names() {
        assert!(is_forbidden_field("password"));
        assert!(is_forbidden_field("PASS_WORD"));
        assert!(is_forbidden_field("private-key"));
        assert!(is_forbidden_field("passphrase"));
        assert!(!is_forbidden_field("host"));
        assert!(!is_forbidden_field("identity_file"));
    }
}
