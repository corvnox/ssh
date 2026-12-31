// SPDX-License-Identifier: GPL-3.0-or-later

//! Integration tests for minimal, agent, exec and cwd invocation options.

pub mod harness;

use std::ffi::OsString;

use corvnox_ssh::{Profile, build_args, build_exec_invocation, build_invocation};
use harness::Sandbox;

fn words(args: Vec<OsString>) -> Vec<String> {
    args.into_iter()
        .map(|arg| arg.into_string().expect("utf8 arg"))
        .collect()
}

#[test]
fn minimal_profile_keeps_strict_defaults_and_system_known_hosts() {
    let profile = Profile {
        name: "min".into(),
        host: "host.example".into(),
        ..Default::default()
    };
    let args = words(build_args(&profile).expect("build args"));
    assert_eq!(args.first().map(String::as_str), Some("-o"));
    assert_eq!(
        args.get(1).map(String::as_str),
        Some("StrictHostKeyChecking=yes")
    );
    assert!(args.contains(&"ForwardAgent=no".to_string()));
    assert!(!args.contains(&"-A".to_string()));
    assert!(!args.contains(&"-t".to_string()));
    assert!(!args.iter().any(|arg| arg.contains("KnownHostsFile")));
    assert_eq!(&args[args.len() - 2..], ["--", "host.example"]);
}

#[test]
fn agent_forwarding_requires_configuration() {
    let profile = Profile {
        host: "host.example".into(),
        use_agent: true,
        ..Default::default()
    };
    let args = words(build_args(&profile).expect("build args"));
    assert!(args.contains(&"-A".to_string()));
    assert!(!args.contains(&"ForwardAgent=no".to_string()));
}

#[test]
fn exec_appends_remote_command_after_destination() {
    let profile = Profile {
        host: "host.example".into(),
        ..Default::default()
    };
    let remote = vec!["echo".to_string(), "hi".to_string()];
    let invocation = build_exec_invocation(&profile, &remote).expect("build exec");
    let args = words(invocation.args().to_vec());
    let tail = &args[args.len() - 4..];
    assert_eq!(tail, ["--", "host.example", "echo", "hi"]);
    assert!(invocation.program().to_string_lossy().contains("ssh"));
}

#[test]
fn cwd_is_carried_to_invocation_when_existing() {
    let sandbox = Sandbox::new();
    let profile = Profile {
        host: "host.example".into(),
        cwd: Some(sandbox.root().to_str().expect("utf8").into()),
        ..Default::default()
    };
    let invocation = build_invocation(&profile).expect("build");
    assert_eq!(invocation.cwd(), Some(sandbox.root()));
}
