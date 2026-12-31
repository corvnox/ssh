// SPDX-License-Identifier: GPL-3.0-or-later

//! Integration tests for injection, control-char and path-traversal rejection.

pub mod harness;

use corvnox_ssh::{ProfileError, load_profiles_from};
use harness::Sandbox;

fn invalid_field(content: &str) -> &'static str {
    let sandbox = Sandbox::new();
    sandbox.write_config("probe.toml", content);
    let profiles = load_profiles_from(sandbox.config()).expect("load");
    assert!(profiles.is_empty(), "profile should be rejected: {content}");
    match &profiles.errors()[0] {
        ProfileError::InvalidField(_, field, _) => field,
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn option_injection_and_whitespace_in_tokens_are_rejected() {
    assert_eq!(invalid_field("host = \"-oProxyCommand=x\"\n"), "host");
    assert_eq!(invalid_field("host = \"bad host\"\n"), "host");
    assert_eq!(invalid_field("host = \"a\\nb\"\n"), "host");
    assert_eq!(invalid_field("host = \"ok\"\nuser = \"-alice\"\n"), "user");
    assert_eq!(invalid_field("host = \"ok\"\nuser = \"a b\"\n"), "user");
    assert_eq!(
        invalid_field("host = \"ok\"\njump_host = \"-Jx\"\n"),
        "jump_host"
    );
    assert_eq!(
        invalid_field("host = \"ok\"\njump_host = \"a b\"\n"),
        "jump_host"
    );
}

#[test]
fn path_traversal_and_unsafe_paths_are_rejected() {
    assert_eq!(
        invalid_field("host = \"ok\"\nidentity_file = \"../key\"\n"),
        "identity_file"
    );
    assert_eq!(
        invalid_field("host = \"ok\"\nidentity_file = \"-key\"\n"),
        "identity_file"
    );
    assert_eq!(
        invalid_field("host = \"ok\"\nidentity_file = \"/dev/null\"\n"),
        "identity_file"
    );
    assert_eq!(
        invalid_field("host = \"ok\"\ncwd = \"relative/dir\"\n"),
        "cwd"
    );
    assert_eq!(
        invalid_field("host = \"ok\"\nuser_known_hosts_file = \"/dev/null\"\n"),
        "user_known_hosts_file"
    );
    assert_eq!(
        invalid_field("host = \"ok\"\nidentity_file = \"/a/../b\"\n"),
        "identity_file"
    );
}

#[test]
fn control_hidden_and_unsafe_display_values_are_rejected() {
    assert_eq!(
        invalid_field("host = \"ok\"\ntitle = \"a\\u001b[31m\"\n"),
        "title"
    );
    assert_eq!(
        invalid_field("host = \"ok\"\ntitle = \"a\\u202eb\"\n"),
        "title"
    );
    assert_eq!(
        invalid_field("host = \"ok\"\ncolor = \"red; rm\"\n"),
        "color"
    );
    assert_eq!(invalid_field("host = \"ok\"\ntags = [\"-bad\"]\n"), "tags");
}
