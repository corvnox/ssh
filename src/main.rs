// SPDX-License-Identifier: GPL-3.0-or-later

//! Entry point for the `corvnox-ssh` command-line tool.

#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    corvnox_ssh::run(args)
}
