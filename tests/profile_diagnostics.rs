// SPDX-License-Identifier: GPL-3.0-or-later

//! Integration tests for profile diagnostics, rejection and secret scrubbing.

pub mod harness;

use corvnox_ssh::{ProfileError, load_profiles_from};
use harness::{MINIMAL_PROFILE, Sandbox};

#[test]
fn invalid_file_is_skipped_and_reported_while_valid_loads() {
    let sandbox = Sandbox::new();
    sandbox.write_config("good.toml", MINIMAL_PROFILE);
    sandbox.write_config("bad.toml", "host = \"-oProxyCommand=x\"\n");
    let profiles = load_profiles_from(sandbox.config()).expect("load");
    assert_eq!(profiles.len(), 1);
    assert!(profiles.get("good").is_ok());
    assert_eq!(profiles.errors().len(), 1);
    assert!(matches!(
        profiles.errors()[0],
        ProfileError::InvalidField(_, "host", _)
    ));
}

#[test]
fn password_and_secret_fields_are_rejected_without_leaking_values() {
    let sandbox = Sandbox::new();
    let marker = "super-secret-value-123";
    sandbox.write_config(
        "leak.toml",
        &format!("host = \"example.com\"\npassword = \"{marker}\"\n"),
    );
    let profiles = load_profiles_from(sandbox.config()).expect("load");
    assert!(profiles.is_empty());
    let error = &profiles.errors()[0];
    assert!(matches!(error, ProfileError::ForbiddenField(_, field) if field == "password"));
    assert!(!format!("{error}").contains(marker));
    assert!(!format!("{error:?}").contains(marker));
}

#[test]
fn unknown_fields_are_rejected() {
    let sandbox = Sandbox::new();
    sandbox.write_config("unknown.toml", "host = \"example.com\"\nfoo = 1\n");
    let profiles = load_profiles_from(sandbox.config()).expect("load");
    assert!(profiles.is_empty());
    assert!(matches!(
        profiles.errors()[0],
        ProfileError::InvalidToml(_, _)
    ));
}

#[test]
fn duplicate_names_are_rejected_case_insensitively() {
    let sandbox = Sandbox::new();
    sandbox.write_config("Prod.toml", MINIMAL_PROFILE);
    sandbox.write_config("prod.toml", MINIMAL_PROFILE);
    sandbox.write_config("other.toml", MINIMAL_PROFILE);
    let profiles = load_profiles_from(sandbox.config()).expect("load");
    assert_eq!(profiles.len(), 1);
    assert!(profiles.get("other").is_ok());
    assert!(matches!(
        profiles.errors()[0],
        ProfileError::DuplicateName(_)
    ));
}

#[test]
fn oversized_file_is_rejected() {
    let sandbox = Sandbox::new();
    let mut body = String::from("host = \"example.com\"\n");
    body.push_str(&"#".repeat(70 * 1024));
    sandbox.write_config("huge.toml", &body);
    let profiles = load_profiles_from(sandbox.config()).expect("load");
    assert!(profiles.is_empty());
    assert!(matches!(
        profiles.errors()[0],
        ProfileError::FileTooLarge(_, _)
    ));
}

#[test]
fn invalid_profile_file_names_are_rejected() {
    let sandbox = Sandbox::new();
    sandbox.write_config("-bad.toml", MINIMAL_PROFILE);
    let profiles = load_profiles_from(sandbox.config()).expect("load");
    assert!(profiles.is_empty());
    assert!(matches!(
        profiles.errors()[0],
        ProfileError::InvalidProfileName(_)
    ));
}
