// SPDX-License-Identifier: GPL-3.0-or-later

//! Integration tests for cwd validation and remote command argument limits.

pub mod harness;

use corvnox_ssh::{CommandError, Profile, build_args, build_exec_invocation};
use harness::Sandbox;

#[test]
fn cwd_must_exist_and_be_a_directory() {
    let sandbox = Sandbox::new();
    let file = sandbox.write_file("not-a-dir", "x");
    let missing = Profile {
        host: "ok.example".into(),
        cwd: Some(
            sandbox
                .root()
                .join("missing")
                .to_string_lossy()
                .into_owned(),
        ),
        ..Default::default()
    };
    assert!(matches!(
        build_args(&missing).expect_err("missing cwd"),
        CommandError::CwdMissing(_)
    ));
    let not_dir = Profile {
        host: "ok.example".into(),
        cwd: Some(file.to_string_lossy().into_owned()),
        ..Default::default()
    };
    assert!(matches!(
        build_args(&not_dir).expect_err("file cwd"),
        CommandError::CwdNotDirectory(_)
    ));
}

#[test]
fn remote_command_arguments_are_bounded_and_control_free() {
    let profile = Profile {
        host: "ok.example".into(),
        ..Default::default()
    };
    assert!(matches!(
        build_exec_invocation(&profile, &[]).expect_err("empty"),
        CommandError::InvalidRemoteCommand
    ));
    let newline = vec!["echo\nid".to_string()];
    assert!(matches!(
        build_exec_invocation(&profile, &newline).expect_err("newline"),
        CommandError::InvalidRemoteCommand
    ));
    let empty = vec![String::new()];
    assert!(matches!(
        build_exec_invocation(&profile, &empty).expect_err("empty arg"),
        CommandError::InvalidRemoteCommand
    ));
    let long = vec!["x".repeat(5000)];
    assert!(matches!(
        build_exec_invocation(&profile, &long).expect_err("long arg"),
        CommandError::InvalidRemoteCommand
    ));
}
