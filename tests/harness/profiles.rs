// SPDX-License-Identifier: GPL-3.0-or-later

//! Reusable valid profile TOML fixtures for integration tests.

/// Minimal profile with only a host.
pub const MINIMAL_PROFILE: &str = "host = \"host.example\"\n";

/// Full profile exercising every documented schema field.
pub const VALID_PROFILE: &str = r##"
host = "example.com"
user = "alice"
port = 2222
identity_file = "keys/id_ed25519"
use_agent = false
jump_host = "bastion@jump.example.com:2200"
cwd = "/tmp"
title = "Example"
color = "#112233"
tags = ["prod", "web"]
request_tty = true
user_known_hosts_file = "known_hosts"
global_known_hosts_file = "/etc/ssh/ssh_known_hosts"

[[forwardings]]
kind = "local"
bind = "127.0.0.1:8080"
target = "127.0.0.1:80"

[[forwardings]]
kind = "remote"
bind = "127.0.0.1:9090"
target = "localhost:90"

[[forwardings]]
kind = "dynamic"
bind = "127.0.0.1:1080"
"##;
