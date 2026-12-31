// SPDX-License-Identifier: GPL-3.0-or-later

//! Integration tests for ports, bounds, forwarding rules and file count limits.

pub mod harness;

use corvnox_ssh::{ProfileError, load_profiles_from};
use harness::{MINIMAL_PROFILE, Sandbox};

fn assert_field_error(content: &str, expected: &str) {
    let sandbox = Sandbox::new();
    sandbox.write_config("probe.toml", content);
    let profiles = load_profiles_from(sandbox.config()).expect("load");
    assert!(profiles.is_empty());
    match &profiles.errors()[0] {
        ProfileError::InvalidField(_, field, _) => assert_eq!(*field, expected),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn port_ranges_are_validated() {
    assert_field_error("host = \"ok\"\nport = 0\n", "port");
    let sandbox = Sandbox::new();
    sandbox.write_config("probe.toml", "host = \"ok\"\nport = 70000\n");
    let profiles = load_profiles_from(sandbox.config()).expect("load");
    assert!(profiles.is_empty());
    assert!(matches!(
        profiles.errors()[0],
        ProfileError::InvalidToml(_, _)
    ));
}

#[test]
fn string_and_list_bounds_are_enforced() {
    let long_host = format!("host = \"{}\"\n", "a".repeat(300));
    assert_field_error(&long_host, "host");
    let long_title = format!("host = \"ok\"\ntitle = \"{}\"\n", "t".repeat(200));
    assert_field_error(&long_title, "title");
    let tags: Vec<String> = (0..17).map(|i| format!("\"tag{i}\"")).collect();
    let many_tags = format!("host = \"ok\"\ntags = [{}]\n", tags.join(","));
    assert_field_error(&many_tags, "tags");
    let long_tag = format!("host = \"ok\"\ntags = [\"{}\"]\n", "x".repeat(40));
    assert_field_error(&long_tag, "tags");
}

#[test]
fn forwarding_rules_and_endpoints_are_validated() {
    let dynamic_target = "host = \"ok\"\n[[forwardings]]\nkind = \"dynamic\"\nbind = \"127.0.0.1:1080\"\ntarget = \"a:1\"\n";
    assert_field_error(dynamic_target, "forwardings.target");
    let missing_target =
        "host = \"ok\"\n[[forwardings]]\nkind = \"local\"\nbind = \"127.0.0.1:8080\"\n";
    assert_field_error(missing_target, "forwardings.target");
    let bad_port =
        "host = \"ok\"\n[[forwardings]]\nkind = \"dynamic\"\nbind = \"127.0.0.1:99999\"\n";
    assert_field_error(bad_port, "forwardings.bind");
    let injection = "host = \"ok\"\n[[forwardings]]\nkind = \"dynamic\"\nbind = \"-oProxy=x:22\"\n";
    assert_field_error(injection, "forwardings.bind");
}

#[test]
fn file_count_limit_is_enforced() {
    let sandbox = Sandbox::new();
    for index in 0..129 {
        sandbox.write_config(&format!("p{index:03}.toml"), MINIMAL_PROFILE);
    }
    let err = load_profiles_from(sandbox.config()).expect_err("must reject too many files");
    assert!(matches!(err, ProfileError::TooManyFiles(128)));
}
