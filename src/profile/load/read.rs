// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded reading of regular profile files with symlink re-checks.

use std::fs;
use std::path::Path;

use super::super::bounds::MAX_FILE_BYTES;
use super::super::error::ProfileError;

/// Reads a regular non-symlink UTF-8 profile file up to the size limit.
pub(super) fn read_bounded(path: &Path) -> Result<String, ProfileError> {
    let metadata = fs::symlink_metadata(path)
        .map_err(|err| ProfileError::FileRead(path.to_path_buf(), err))?;
    let file_type = metadata.file_type();
    if file_type.is_symlink() || !file_type.is_file() {
        return Err(ProfileError::NotRegularFile(path.to_path_buf()));
    }
    if metadata.len() > MAX_FILE_BYTES {
        return Err(ProfileError::FileTooLarge(
            path.to_path_buf(),
            MAX_FILE_BYTES,
        ));
    }
    let bytes = fs::read(path).map_err(|err| ProfileError::FileRead(path.to_path_buf(), err))?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(ProfileError::FileTooLarge(
            path.to_path_buf(),
            MAX_FILE_BYTES,
        ));
    }
    String::from_utf8(bytes)
        .map_err(|_| ProfileError::InvalidToml(path.to_path_buf(), "file is not UTF-8".into()))
}
