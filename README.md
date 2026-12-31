# corvnox-ssh

Optional external SSH session manager add-on for Corvnox (Fase 3 Stage A).
It is a standalone crate with no core changes and uses the system `ssh` binary
as its only authentication and transport backend.

## Install

```sh
cargo install --path .
```

## Profiles

Profiles live in `~/.config/corvnox/ssh/*.toml`; override the directory with
`CORVNOX_SSH_CONFIG` (used by tests). The profile name is the file stem.

```toml
host = "example.com"
user = "alice"
port = 2222
identity_file = "keys/id_ed25519"   # relative paths resolve next to the config
use_agent = false                   # true adds -A (agent forwarding)
jump_host = "bastion@jump.example.com:2200"
cwd = "/home/alice/work"            # local working directory for ssh
title = "Example"
color = "#112233"
tags = ["prod", "web"]
request_tty = true                  # adds -t

[[forwardings]]
kind = "local"                      # local | remote | dynamic
bind = "127.0.0.1:8080"
target = "127.0.0.1:80"

[[forwardings]]
kind = "dynamic"
bind = "127.0.0.1:1080"
```

## CLI

```sh
corvnox-ssh list
corvnox-ssh show prod
corvnox-ssh check prod                 # validate + print argv, no execution
corvnox-ssh connect prod               # spawn system ssh, propagate exit code
corvnox-ssh connect --dry-run prod     # print argv, no execution
corvnox-ssh exec prod -- uname -a       # append remote command after destination
```

Exit codes: `0` success, `2` usage, `3` profile load/lookup, `4` command
building, `5` spawn failure; a spawned `ssh` exit status is propagated.

## Security model

- Host-key checking is always `StrictHostKeyChecking=yes`; `accept-new` and
  `no` are never emitted. `UserKnownHostsFile`/`GlobalKnownHostsFile` stay at
  system defaults unless a validated profile override is present.
- Connect timeout (10s) and server keepalives (30s, 3 misses) are always set;
  agent forwarding is disabled unless `use_agent = true`.
- Passwords, passphrases, tokens and private-key material are rejected as
  forbidden/unknown fields and never stored, printed or logged.
- Values reject control characters, hidden bidi/zero-width characters,
  whitespace where not allowed, leading `-` option injection and `..` path
  traversal. Identity and known-hosts paths resolve relative to the profile
  directory; `/dev/null` and OpenSSH `%` tokens are rejected.
- Loading scans only direct regular `*.toml` files (no recursion, no symlinks),
  capped at 128 files and 64 KiB each, with sorted results, duplicate-name
  rejection and typed diagnostics. Invalid files are skipped and reported.
- Invocation uses `std::process::Command` with an explicit argv, never a shell
  string. `CORVNOX_SSH_BIN` overrides the executable path for testing.

## Limitations

- No password or key storage, no askpass helper and no host-key auto-accept;
  authentication is interactive or delegated to `ssh-agent`/key files.
- Uses the system `ssh`/`ssh-agent`. Windows requires OpenSSH client or an
  explicit `CORVNOX_SSH_BIN` pointing at a compatible client (plink syntax is
  not translated).
- `cwd` is the local working directory of the `ssh` process; changing the
  remote directory needs shell integration planned for Stage B.
- Stage A has no native window/palette/persistence integration; call the
  library API (`load_profiles`, `build_invocation`, `build_exec_invocation`).
