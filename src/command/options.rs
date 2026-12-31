// SPDX-License-Identifier: GPL-3.0-or-later

//! Fixed timeouts, keepalive values and remote argument bounds.

pub(super) const CONNECT_TIMEOUT_SECS: u8 = 10;
pub(super) const SERVER_ALIVE_INTERVAL_SECS: u16 = 30;
pub(super) const SERVER_ALIVE_COUNT_MAX: u8 = 3;
pub(super) const MAX_REMOTE_ARGS: usize = 64;
pub(super) const MAX_REMOTE_ARG_LEN: usize = 4096;
