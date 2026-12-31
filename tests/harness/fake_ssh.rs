// SPDX-License-Identifier: GPL-3.0-or-later

//! Fake `ssh` executable that records arguments and returns a fixed code.

use std::fs;
use std::path::PathBuf;

use super::sandbox::{Sandbox, make_executable};

/// Installed fake SSH script and its log file path.
pub struct FakeSsh {
    /// Executable path to pass through `CORVNOX_SSH_BIN`.
    pub program: PathBuf,
    /// File written by the script when it is actually executed.
    pub log: PathBuf,
}

/// Installs a shell script named `name` that logs args and exits `exit_code`.
pub fn install_fake_ssh(sandbox: &Sandbox, name: &str, exit_code: u8) -> FakeSsh {
    let program = sandbox.root().join(name);
    let log = sandbox.root().join(format!("{name}.log"));
    let log_display = log.display().to_string().replace('\'', "'\\''");
    let script = format!(
        "#!/bin/sh\n{{\n  for arg in \"$@\"; do\n    printf '%s\\n' \"$arg\"\n  done\n  printf 'CWD=%s\\n' \"$(pwd)\"\n}} > '{log_display}'\nexit {exit_code}\n"
    );
    fs::write(&program, script).expect("write fake ssh");
    make_executable(&program);
    FakeSsh { program, log }
}

impl FakeSsh {
    /// True once the fake script has been executed.
    pub fn executed(&self) -> bool {
        self.log.exists()
    }

    /// Recorded argument lines and final `CWD=...` line.
    pub fn log_lines(&self) -> Vec<String> {
        fs::read_to_string(&self.log)
            .unwrap_or_default()
            .lines()
            .map(str::to_string)
            .collect()
    }
}
