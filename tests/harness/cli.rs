// SPDX-License-Identifier: GPL-3.0-or-later

//! Subprocess helper for invoking the built `corvnox-ssh` binary.

use std::path::Path;
use std::process::{Command, Output};

/// Runs the CLI with explicit config and optional SSH binary overrides.
pub fn run_cli(config: &Path, ssh_bin: Option<&Path>, args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_corvnox-ssh"));
    command.env("CORVNOX_SSH_CONFIG", config);
    match ssh_bin {
        Some(path) => {
            command.env("CORVNOX_SSH_BIN", path);
        }
        None => {
            command.env_remove("CORVNOX_SSH_BIN");
        }
    }
    command.args(args);
    command.output().expect("spawn corvnox-ssh")
}
