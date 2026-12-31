// SPDX-License-Identifier: GPL-3.0-or-later

//! CLI run/execute entry points and error-to-exit-code mapping.

use std::ffi::OsString;
use std::process::ExitCode;

use super::{CliError, args, dispatch};

/// Runs the CLI with the provided arguments (without argv[0]) and returns a code.
pub fn run<I>(args: I) -> ExitCode
where
    I: IntoIterator<Item = OsString>,
{
    let collected: Vec<OsString> = args.into_iter().collect();
    match execute(collected) {
        Ok(code) => code,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(err.exit_code())
        }
    }
}

/// Parses and dispatches one CLI invocation, returning a typed error on failure.
pub fn execute(args: Vec<OsString>) -> Result<ExitCode, CliError> {
    let action = args::parse_args(args)?;
    dispatch::dispatch(action)
}
