// SPDX-License-Identifier: GPL-3.0-or-later

//! Strict system `ssh` invocation construction.

mod base;
mod build;
mod connect;
mod error;
mod forward;
mod identity;
mod invocation;
mod options;
mod program;
mod remote;

pub use build::{build_args, build_exec_invocation, build_invocation};
pub use error::CommandError;
pub use invocation::SshInvocation;
pub use program::ssh_program;
