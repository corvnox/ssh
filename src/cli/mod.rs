// SPDX-License-Identifier: GPL-3.0-or-later

//! Command-line interface wiring for `corvnox-ssh`.

mod args;
mod commands;
mod dispatch;
mod error;
mod render;
mod report;
mod run;

pub use error::CliError;
pub use run::{execute, run};
