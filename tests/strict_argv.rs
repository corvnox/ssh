// SPDX-License-Identifier: GPL-3.0-or-later

//! Integration tests for the full strict SSH argument vector.

pub mod harness;

use std::ffi::OsString;

use corvnox_ssh::{ForwardKind, Forwarding, Profile, build_args};

fn words(args: Vec<OsString>) -> Vec<String> {
    args.into_iter()
        .map(|arg| arg.into_string().expect("utf8 arg"))
        .collect()
}

#[test]
fn full_profile_emits_expected_strict_argv() {
    let profile = Profile {
        name: "prod".into(),
        host: "example.com".into(),
        user: Some("alice".into()),
        port: Some(2222),
        identity_file: Some("/abs/id_ed25519".into()),
        use_agent: false,
        jump_host: Some("bastion@jump.example.com:2200".into()),
        forwardings: vec![
            Forwarding {
                kind: ForwardKind::Local,
                bind: "127.0.0.1:8080".into(),
                target: Some("127.0.0.1:80".into()),
            },
            Forwarding {
                kind: ForwardKind::Remote,
                bind: "127.0.0.1:9090".into(),
                target: Some("localhost:90".into()),
            },
            Forwarding {
                kind: ForwardKind::Dynamic,
                bind: "127.0.0.1:1080".into(),
                target: None,
            },
        ],
        cwd: None,
        title: None,
        color: None,
        tags: vec![],
        user_known_hosts_file: Some("/abs/known_hosts".into()),
        global_known_hosts_file: Some("/abs/global_known_hosts".into()),
        request_tty: true,
    };
    let args = words(build_args(&profile).expect("build args"));
    let expected = vec![
        "-o",
        "StrictHostKeyChecking=yes",
        "-o",
        "ConnectTimeout=10",
        "-o",
        "ServerAliveInterval=30",
        "-o",
        "ServerAliveCountMax=3",
        "-o",
        "ForwardAgent=no",
        "-o",
        "UserKnownHostsFile=/abs/known_hosts",
        "-o",
        "GlobalKnownHostsFile=/abs/global_known_hosts",
        "-i",
        "/abs/id_ed25519",
        "-p",
        "2222",
        "-l",
        "alice",
        "-J",
        "bastion@jump.example.com:2200",
        "-L",
        "127.0.0.1:8080:127.0.0.1:80",
        "-R",
        "127.0.0.1:9090:localhost:90",
        "-D",
        "127.0.0.1:1080",
        "-t",
        "--",
        "example.com",
    ];
    assert_eq!(args, expected);
}
