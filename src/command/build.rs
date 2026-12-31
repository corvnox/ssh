// SPDX-License-Identifier: GPL-3.0-or-later

//! Public invocation builders with defense-in-depth validation.

use std::ffi::OsString;
use std::path::PathBuf;

use super::error::CommandError;
use super::invocation::SshInvocation;
use super::program::ssh_program;
use super::{base, connect, forward, identity, remote};
use crate::profile::{FieldError, Profile, validate_loaded};

/// Builds and returns only the argument vector (excluding the program name).
pub fn build_args(profile: &Profile) -> Result<Vec<OsString>, CommandError> {
    validate(profile)?;
    Ok(assemble(profile))
}

/// Builds a complete strict SSH invocation without executing anything.
pub fn build_invocation(profile: &Profile) -> Result<SshInvocation, CommandError> {
    validate(profile)?;
    let program = ssh_program()?;
    Ok(SshInvocation {
        program,
        args: assemble(profile),
        cwd: profile.cwd.as_ref().map(PathBuf::from),
    })
}

/// Builds an invocation that appends a remote command after the destination.
pub fn build_exec_invocation(
    profile: &Profile,
    remote_args: &[String],
) -> Result<SshInvocation, CommandError> {
    remote::validate_remote(remote_args)?;
    let mut invocation = build_invocation(profile)?;
    for arg in remote_args {
        invocation.args.push(OsString::from(arg));
    }
    Ok(invocation)
}

fn validate(profile: &Profile) -> Result<(), CommandError> {
    validate_loaded(profile)
        .map_err(|err: FieldError| CommandError::InvalidProfile(err.field(), err.reason()))?;
    if let Some(cwd) = &profile.cwd {
        validate_cwd(cwd)?;
    }
    Ok(())
}

fn validate_cwd(cwd: &str) -> Result<(), CommandError> {
    let path = PathBuf::from(cwd);
    let metadata = std::fs::metadata(&path).map_err(|_| CommandError::CwdMissing(path.clone()))?;
    if !metadata.is_dir() {
        return Err(CommandError::CwdNotDirectory(path));
    }
    Ok(())
}

fn assemble(profile: &Profile) -> Vec<OsString> {
    let mut args = Vec::new();
    base::push_base(&mut args, profile);
    identity::push_identity(&mut args, profile);
    connect::push_connection(&mut args, profile);
    forward::push_forwardings(&mut args, profile);
    if profile.request_tty {
        args.push(OsString::from("-t"));
    }
    args.push(OsString::from("--"));
    args.push(OsString::from(&profile.host));
    args
}
