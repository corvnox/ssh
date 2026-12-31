// SPDX-License-Identifier: GPL-3.0-or-later

//! Integration tests for connect/exec spawning, exit codes and cwd handling.

pub mod harness;

use harness::{MINIMAL_PROFILE, Sandbox, install_fake_ssh, run_cli};

#[test]
fn connect_executes_fake_ssh_and_propagates_exit_code() {
    let sandbox = Sandbox::new();
    sandbox.write_config("prod.toml", MINIMAL_PROFILE);
    let fake = install_fake_ssh(&sandbox, "fake-ssh.sh", 42);

    let output = run_cli(sandbox.config(), Some(&fake.program), &["connect", "prod"]);
    assert_eq!(output.status.code(), Some(42));
    assert!(fake.executed());
    let lines = fake.log_lines();
    assert_eq!(lines[1], "StrictHostKeyChecking=yes");
    assert!(lines.contains(&"--".to_string()));
    assert!(lines.contains(&"host.example".to_string()));
    assert!(lines.last().is_some_and(|line| line.starts_with("CWD=")));
}

#[test]
fn exec_appends_remote_arguments_and_succeeds() {
    let sandbox = Sandbox::new();
    sandbox.write_config("prod.toml", MINIMAL_PROFILE);
    let fake = install_fake_ssh(&sandbox, "fake-ssh.sh", 0);

    let output = run_cli(
        sandbox.config(),
        Some(&fake.program),
        &["exec", "prod", "--", "echo", "hi"],
    );
    assert!(output.status.success());
    let lines = fake.log_lines();
    assert!(lines.contains(&"host.example".to_string()));
    let tail = &lines[lines.len() - 5..];
    assert_eq!(tail[0], "--");
    assert_eq!(tail[1], "host.example");
    assert_eq!(tail[2], "echo");
    assert_eq!(tail[3], "hi");
}

#[test]
fn cwd_is_applied_to_child_process() {
    let sandbox = Sandbox::new();
    let cwd = std::fs::canonicalize(sandbox.root()).expect("canonical root");
    let content = format!(
        "host = \"host.example\"\ncwd = \"{}\"\n",
        cwd.to_str().expect("utf8 path")
    );
    sandbox.write_config("withcwd.toml", &content);
    let fake = install_fake_ssh(&sandbox, "fake-ssh.sh", 0);

    let output = run_cli(
        sandbox.config(),
        Some(&fake.program),
        &["connect", "withcwd"],
    );
    assert!(output.status.success());
    let lines = fake.log_lines();
    let expected = format!("CWD={}", cwd.display());
    assert_eq!(lines.last(), Some(&expected));
}

#[test]
fn spawn_failure_and_empty_exec_return_typed_codes() {
    let sandbox = Sandbox::new();
    sandbox.write_config("prod.toml", MINIMAL_PROFILE);
    let missing = sandbox.root().join("no-such-ssh");
    let output = run_cli(sandbox.config(), Some(&missing), &["connect", "prod"]);
    assert_eq!(output.status.code(), Some(5));
    assert!(String::from_utf8_lossy(&output.stderr).contains("failed to start ssh"));
    let exec_empty = run_cli(sandbox.config(), Some(&missing), &["exec", "prod"]);
    assert_eq!(exec_empty.status.code(), Some(2));
}
