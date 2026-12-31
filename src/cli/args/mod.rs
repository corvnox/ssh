// SPDX-License-Identifier: GPL-3.0-or-later

//! Argument parsing for the `corvnox-ssh` command-line interface.

mod action;
mod parse;

pub(crate) use action::Action;
pub(crate) use parse::parse_args;
