// SPDX-License-Identifier: GPL-3.0-or-later

//! One-line shell-style rendering of a resolved invocation for `check`/dry-run.

use super::quote::quote_word;
use crate::command::SshInvocation;

/// Renders program and arguments joined by spaces with display-only quoting.
pub(crate) fn shell_line(invocation: &SshInvocation) -> String {
    let mut parts = Vec::with_capacity(invocation.args().len() + 1);
    parts.push(quote_word(invocation.program()));
    for arg in invocation.args() {
        parts.push(quote_word(arg));
    }
    parts.join(" ")
}
