// SPDX-License-Identifier: GPL-3.0-or-later

//! Sorted, non-recursive scanning of regular `*.toml` profile files.

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use super::super::bounds::MAX_FILES;
use super::super::error::ProfileError;

/// Lists regular `.toml` files directly inside `root`, skipping symlinks.
pub(super) fn toml_entries(root: &Path) -> Result<Vec<PathBuf>, ProfileError> {
    let reader =
        fs::read_dir(root).map_err(|err| ProfileError::ConfigDirRead(root.to_path_buf(), err))?;
    let mut paths = Vec::new();
    for entry in reader {
        let entry = entry.map_err(|err| ProfileError::ConfigDirRead(root.to_path_buf(), err))?;
        let path = entry.path();
        if path.extension().and_then(OsStr::to_str) != Some("toml") {
            continue;
        }
        let metadata =
            fs::symlink_metadata(&path).map_err(|err| ProfileError::FileRead(path.clone(), err))?;
        let file_type = metadata.file_type();
        if file_type.is_symlink() || !file_type.is_file() {
            continue;
        }
        paths.push(path);
        if paths.len() > MAX_FILES {
            return Err(ProfileError::TooManyFiles(MAX_FILES));
        }
    }
    paths.sort();
    Ok(paths)
}
