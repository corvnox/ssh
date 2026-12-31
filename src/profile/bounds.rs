// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounds for profile documents, values, paths and lists.

pub(super) const MAX_FILES: usize = 128;
pub(super) const MAX_FILE_BYTES: u64 = 64 * 1024;
pub(super) const MAX_NAME_LEN: usize = 64;
pub(super) const MAX_HOST_LEN: usize = 253;
pub(super) const MAX_USER_LEN: usize = 64;
pub(super) const MAX_JUMP_LEN: usize = 512;
pub(super) const MAX_PATH_LEN: usize = 1024;
pub(super) const MAX_TITLE_LEN: usize = 128;
pub(super) const MAX_COLOR_LEN: usize = 32;
pub(super) const MAX_TAG_LEN: usize = 32;
pub(super) const MAX_TAGS: usize = 16;
pub(super) const MAX_FORWARDINGS: usize = 32;
pub(super) const MAX_FORWARD_LEN: usize = 256;
