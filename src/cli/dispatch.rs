// SPDX-License-Identifier: GPL-3.0-or-later

//! Command dispatch to handlers and profile loading boundary.

use std::process::ExitCode;

use super::CliError;
use super::args::Action;
use super::commands;
use super::report;
use crate::profile::{Profiles, load_profiles};

pub(crate) fn dispatch(action: Action) -> Result<ExitCode, CliError> {
    match action {
        Action::Help => {
            commands::print_help();
            Ok(ExitCode::SUCCESS)
        }
        Action::List => {
            let profiles = load()?;
            report::warn(&profiles);
            commands::list(&profiles);
            Ok(ExitCode::SUCCESS)
        }
        Action::Show(profile) => {
            let profiles = load()?;
            report::warn(&profiles);
            commands::show(&profiles, &profile)?;
            Ok(ExitCode::SUCCESS)
        }
        Action::Check(profile) => {
            let profiles = load()?;
            report::warn(&profiles);
            commands::check(&profiles, &profile)?;
            Ok(ExitCode::SUCCESS)
        }
        Action::Connect { profile, dry_run } => {
            let profiles = load()?;
            report::warn(&profiles);
            commands::connect(&profiles, &profile, dry_run)
        }
        Action::Exec { profile, remote } => {
            let profiles = load()?;
            report::warn(&profiles);
            commands::exec(&profiles, &profile, &remote)
        }
    }
}

fn load() -> Result<Profiles, CliError> {
    load_profiles().map_err(CliError::Profile)
}
