// SPDX-License-Identifier: GPL-3.0-or-later

//! Strict, small argument parser with helpful usage errors.

use std::ffi::OsString;

use super::action::Action;
use crate::cli::CliError;

pub(crate) fn parse_args(args: Vec<OsString>) -> Result<Action, CliError> {
    let mut words = Vec::with_capacity(args.len());
    for arg in args {
        let word = arg
            .into_string()
            .map_err(|_| CliError::Usage("arguments must be valid UTF-8".into()))?;
        words.push(word);
    }
    let Some((command, rest)) = words.split_first() else {
        return Err(CliError::Usage(
            "missing command; run `corvnox-ssh --help`".into(),
        ));
    };
    match command.as_str() {
        "help" | "-h" | "--help" => Ok(Action::Help),
        "list" => list(rest),
        "show" => single(rest).map(Action::Show),
        "check" => single(rest).map(Action::Check),
        "connect" => connect(rest),
        "exec" => exec(rest),
        other => Err(CliError::Usage(format!(
            "unknown command `{other}`; run `corvnox-ssh --help`"
        ))),
    }
}

fn list(rest: &[String]) -> Result<Action, CliError> {
    if rest.is_empty() {
        Ok(Action::List)
    } else {
        Err(CliError::Usage("`list` takes no arguments".into()))
    }
}

fn single(rest: &[String]) -> Result<String, CliError> {
    match rest {
        [profile] if !profile.starts_with('-') => Ok(profile.clone()),
        [profile] => Err(CliError::Usage(format!("invalid profile name `{profile}`"))),
        [] => Err(CliError::Usage("missing profile name".into())),
        _ => Err(CliError::Usage("too many arguments".into())),
    }
}

fn connect(rest: &[String]) -> Result<Action, CliError> {
    let mut dry_run = false;
    let mut profile = None;
    for word in rest {
        if word == "--dry-run" {
            dry_run = true;
        } else if word.starts_with('-') {
            return Err(CliError::Usage(format!("unknown option `{word}`")));
        } else if profile.replace(word.clone()).is_some() {
            return Err(CliError::Usage("too many arguments".into()));
        }
    }
    let profile = profile.ok_or_else(|| CliError::Usage("connect requires a profile".into()))?;
    Ok(Action::Connect { profile, dry_run })
}

fn exec(rest: &[String]) -> Result<Action, CliError> {
    let Some((profile, tail)) = rest.split_first() else {
        return Err(CliError::Usage(
            "exec requires a profile and command".into(),
        ));
    };
    if profile.starts_with('-') {
        return Err(CliError::Usage(format!("invalid profile name `{profile}`")));
    }
    let tail = if tail.first().map(String::as_str) == Some("--") {
        &tail[1..]
    } else {
        tail
    };
    if tail.is_empty() {
        return Err(CliError::Usage("exec requires a remote command".into()));
    }
    Ok(Action::Exec {
        profile: profile.clone(),
        remote: tail.to_vec(),
    })
}
