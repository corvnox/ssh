// SPDX-License-Identifier: GPL-3.0-or-later

//! Integration tests for CLI list/show/check and dry-run inspection.

pub mod harness;

use corvnox_ssh::ProfileError;
use harness::{MINIMAL_PROFILE, Sandbox, VALID_PROFILE, install_fake_ssh, run_cli};

#[test]
fn list_show_and_check_use_config_override_without_executing_ssh() {
    let sandbox = Sandbox::new();
    sandbox.write_config("alpha.toml", MINIMAL_PROFILE);
    sandbox.write_config("prod.toml", VALID_PROFILE);
    let fake = install_fake_ssh(&sandbox, "fake-ssh.sh", 17);

    let list = run_cli(sandbox.config(), Some(&fake.program), &["list"]);
    assert!(list.status.success());
    let stdout = String::from_utf8_lossy(&list.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(
        lines,
        vec!["alpha\thost.example", "prod\talice@example.com:2222"]
    );

    let show = run_cli(sandbox.config(), Some(&fake.program), &["show", "prod"]);
    assert!(show.status.success());
    let shown = String::from_utf8_lossy(&show.stdout);
    assert!(shown.contains("host: example.com"));
    assert!(shown.contains("title: Example"));
    assert!(shown.contains("forwarding: -L 127.0.0.1:8080 -> 127.0.0.1:80"));

    let check = run_cli(sandbox.config(), Some(&fake.program), &["check", "prod"]);
    assert!(check.status.success());
    let rendered = String::from_utf8_lossy(&check.stdout);
    assert!(rendered.contains("-o StrictHostKeyChecking=yes"));
    assert!(!rendered.contains("StrictHostKeyChecking=accept-new"));
    assert!(rendered.contains("-- example.com"));
    assert!(rendered.contains("fake-ssh.sh"));
    assert!(!fake.executed(), "check must never execute ssh");

    let dry = run_cli(
        sandbox.config(),
        Some(&fake.program),
        &["connect", "--dry-run", "prod"],
    );
    assert!(dry.status.success());
    assert!(String::from_utf8_lossy(&dry.stdout).contains("-- example.com"));
    assert!(!fake.executed(), "dry-run must never execute ssh");
}

#[test]
fn invalid_profiles_are_reported_as_warnings_while_listing() {
    let sandbox = Sandbox::new();
    sandbox.write_config("good.toml", MINIMAL_PROFILE);
    sandbox.write_config("bad.toml", "host = \"ok\"\npassword = \"xyz\"\n");
    let output = run_cli(sandbox.config(), None, &["list"]);
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("good"));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("forbidden field `password`"));
    assert!(!stderr.contains("xyz"));
}

#[test]
fn missing_profile_and_bad_usage_have_typed_exit_codes() {
    let sandbox = Sandbox::new();
    sandbox.write_config("prod.toml", MINIMAL_PROFILE);
    let missing = run_cli(sandbox.config(), None, &["check", "nope"]);
    assert_eq!(missing.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&missing.stderr).contains("not found"));
    let usage = run_cli(sandbox.config(), None, &["frobnicate"]);
    assert_eq!(usage.status.code(), Some(2));
    let missing_arg = run_cli(sandbox.config(), None, &["connect"]);
    assert_eq!(missing_arg.status.code(), Some(2));
    let not_found = corvnox_ssh::Profiles::default();
    assert!(matches!(not_found.get("x"), Err(ProfileError::NotFound(_))));
}
