// SPDX-License-Identifier: GPL-3.0-or-later

//! Integration tests for adversarial profile rejection in the command builder.

pub mod harness;

use corvnox_ssh::{CommandError, ForwardKind, Forwarding, Profile, build_args};

fn assert_invalid(profile: &Profile, field: &str) {
    let err = build_args(profile).expect_err("must reject");
    match err {
        CommandError::InvalidProfile(actual, _) => assert_eq!(actual, field),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn adversarial_values_are_rejected_before_building_args() {
    let host_inject = Profile {
        host: "-oProxyCommand=id".into(),
        ..Default::default()
    };
    assert_invalid(&host_inject, "host");
    let host_space = Profile {
        host: "bad host".into(),
        ..Default::default()
    };
    assert_invalid(&host_space, "host");
    let user_inject = Profile {
        host: "ok.example".into(),
        user: Some("-root".into()),
        ..Default::default()
    };
    assert_invalid(&user_inject, "user");
    let jump_inject = Profile {
        host: "ok.example".into(),
        jump_host: Some("-oProxyCommand=x".into()),
        ..Default::default()
    };
    assert_invalid(&jump_inject, "jump_host");
    let relative_identity = Profile {
        host: "ok.example".into(),
        identity_file: Some("relative/key".into()),
        ..Default::default()
    };
    assert_invalid(&relative_identity, "identity_file");
    let null_known = Profile {
        host: "ok.example".into(),
        user_known_hosts_file: Some("/dev/null".into()),
        ..Default::default()
    };
    assert_invalid(&null_known, "user_known_hosts_file");
    let bad_forward = Profile {
        host: "ok.example".into(),
        forwardings: vec![Forwarding {
            kind: ForwardKind::Dynamic,
            bind: "127.0.0.1:1080".into(),
            target: Some("evil:1".into()),
        }],
        ..Default::default()
    };
    assert_invalid(&bad_forward, "forwardings.target");
}
