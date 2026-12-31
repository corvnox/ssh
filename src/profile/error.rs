// SPDX-License-Identifier: GPL-3.0-or-later

//! Typed profile loading and validation errors.

use std::fmt;
use std::path::PathBuf;

/// Errors produced while locating, parsing, validating or querying profiles.
#[derive(Debug)]
pub enum ProfileError {
    /// The profile directory could not be determined from the environment.
    ConfigDirUnavailable,
    /// The profile directory could not be read.
    ConfigDirRead(PathBuf, std::io::Error),
    /// The directory contains more `*.toml` files than the configured limit.
    TooManyFiles(usize),
    /// A profile file exceeds the configured byte limit.
    FileTooLarge(PathBuf, u64),
    /// A profile entry changed into a symlink or non-regular file.
    NotRegularFile(PathBuf),
    /// A profile file could not be read.
    FileRead(PathBuf, std::io::Error),
    /// TOML parsing failed; the message is sanitized and omits source lines.
    InvalidToml(PathBuf, String),
    /// A forbidden secret-bearing field was present in a profile.
    ForbiddenField(PathBuf, String),
    /// A profile field failed validation; only the field name and reason are kept.
    InvalidField(PathBuf, &'static str, &'static str),
    /// The profile file name does not form a valid profile name.
    InvalidProfileName(PathBuf),
    /// Two profile files map to the same case-insensitive profile name.
    DuplicateName(String),
    /// The requested profile name does not exist.
    NotFound(String),
}

impl fmt::Display for ProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ConfigDirUnavailable => {
                write!(f, "cannot determine the profile config directory")
            }
            Self::ConfigDirRead(path, err) => {
                write!(
                    f,
                    "cannot read profile directory `{}`: {err}",
                    path.display()
                )
            }
            Self::TooManyFiles(limit) => write!(f, "too many profile files (limit {limit})"),
            Self::FileTooLarge(path, limit) => {
                write!(f, "`{}` exceeds the {limit}-byte limit", path.display())
            }
            Self::NotRegularFile(path) => {
                write!(f, "`{}` is not a regular file", path.display())
            }
            Self::FileRead(path, err) => {
                write!(f, "cannot read `{}`: {err}", path.display())
            }
            Self::InvalidToml(path, message) => {
                write!(f, "invalid profile `{}`: {message}", path.display())
            }
            Self::ForbiddenField(path, field) => {
                write!(f, "`{}` contains forbidden field `{field}`", path.display())
            }
            Self::InvalidField(path, field, reason) => {
                write!(f, "`{}` has invalid `{field}`: {reason}", path.display())
            }
            Self::InvalidProfileName(path) => {
                write!(f, "`{}` is not a valid profile file name", path.display())
            }
            Self::DuplicateName(name) => write!(f, "duplicate profile name `{name}`"),
            Self::NotFound(name) => write!(f, "profile `{name}` not found"),
        }
    }
}

impl std::error::Error for ProfileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::ConfigDirRead(_, err) | Self::FileRead(_, err) => Some(err),
            _ => None,
        }
    }
}
