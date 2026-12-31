// SPDX-License-Identifier: GPL-3.0-or-later

//! Help text for the command-line tool.

/// Prints concise usage information to stdout.
pub(crate) fn print_help() {
    println!(
        "corvnox-ssh — optional external SSH session manager\n\
         \n\
         USAGE:\n\
         \x20 corvnox-ssh list\n\
         \x20 corvnox-ssh show <profile>\n\
         \x20 corvnox-ssh check <profile>\n\
         \x20 corvnox-ssh connect [--dry-run] <profile>\n\
         \x20 corvnox-ssh exec <profile> [--] <command>...\n\
         \n\
         Profiles are loaded from ~/.config/corvnox/ssh/*.toml or\n\
         CORVNOX_SSH_CONFIG. CORVNOX_SSH_BIN overrides the system ssh binary.\n\
         Passwords and private keys are never stored; host keys stay strict."
    );
}
