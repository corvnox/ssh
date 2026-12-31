// SPDX-License-Identifier: GPL-3.0-or-later

//! Integration tests for bounded profile directory loading.

pub mod harness;

use corvnox_ssh::{ForwardKind, ProfileError, load_profiles_from};
use harness::{MINIMAL_PROFILE, Sandbox, VALID_PROFILE};

#[test]
fn loads_all_schema_fields_and_resolves_relative_paths() {
    let sandbox = Sandbox::new();
    sandbox.write_config("prod.toml", VALID_PROFILE);
    let profiles = load_profiles_from(sandbox.config()).expect("load profiles");
    assert!(profiles.errors().is_empty());
    let profile = profiles.get("prod").expect("profile exists");
    assert_eq!(profile.host, "example.com");
    assert_eq!(profile.user.as_deref(), Some("alice"));
    assert_eq!(profile.port, Some(2222));
    let expected_id = sandbox.config().join("keys/id_ed25519");
    assert_eq!(
        profile.identity_file.as_deref(),
        expected_id.to_str().expect("utf8 path").into()
    );
    let expected_known = sandbox.config().join("known_hosts");
    assert_eq!(
        profile.user_known_hosts_file.as_deref(),
        expected_known.to_str().expect("utf8 path").into()
    );
    assert_eq!(
        profile.global_known_hosts_file.as_deref(),
        Some("/etc/ssh/ssh_known_hosts")
    );
    assert!(!profile.use_agent);
    assert!(profile.request_tty);
    assert_eq!(profile.forwardings.len(), 3);
    assert_eq!(profile.forwardings[0].kind, ForwardKind::Local);
    assert_eq!(profile.forwardings[2].kind, ForwardKind::Dynamic);
    assert_eq!(profile.tags, vec!["prod", "web"]);
}

#[test]
fn profiles_are_sorted_and_skip_non_toml_and_directories() {
    let sandbox = Sandbox::new();
    sandbox.write_config("zeta.toml", MINIMAL_PROFILE);
    sandbox.write_config("alpha.toml", MINIMAL_PROFILE);
    sandbox.write_config("notes.txt", MINIMAL_PROFILE);
    std::fs::create_dir(sandbox.config().join("folder.toml")).expect("mkdir");
    let profiles = load_profiles_from(sandbox.config()).expect("load");
    let names: Vec<&str> = profiles.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, vec!["alpha", "zeta"]);
}

#[cfg(unix)]
#[test]
fn symlink_profiles_are_skipped() {
    let sandbox = Sandbox::new();
    sandbox.write_config("real.toml", MINIMAL_PROFILE);
    std::os::unix::fs::symlink(
        sandbox.config().join("real.toml"),
        sandbox.config().join("link.toml"),
    )
    .expect("symlink");
    let profiles = load_profiles_from(sandbox.config()).expect("load");
    assert_eq!(profiles.len(), 1);
    assert!(profiles.get("link").is_err());
}

#[test]
fn missing_directory_is_a_typed_error() {
    let sandbox = Sandbox::new();
    let missing = sandbox.root().join("absent");
    let err = load_profiles_from(&missing).expect_err("must fail");
    assert!(matches!(err, ProfileError::ConfigDirRead(_, _)));
}
