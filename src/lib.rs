// SPDX-License-Identifier: GPL-3.0-or-later

//! Optional external SSH session manager add-on for Corvnox.
//!
//! The crate loads bounded profile files from `~/.config/corvnox/ssh/*.toml`
//! (or `CORVNOX_SSH_CONFIG`), validates them and builds strict `ssh`
//! invocations. It never stores, renders or logs passwords or private keys;
//! the system `ssh` binary and `ssh-agent` are the only authentication backend.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod cli;
mod command;
mod profile;
mod session;

pub use cli::{CliError, execute, run};
pub use command::{
    CommandError, SshInvocation, build_args, build_exec_invocation, build_invocation, ssh_program,
};
pub use profile::{
    ForwardKind, Forwarding, Profile, ProfileError, Profiles, load_profiles, load_profiles_from,
    profiles_dir,
};
