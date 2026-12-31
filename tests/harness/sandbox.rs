// SPDX-License-Identifier: GPL-3.0-or-later

//! Temporary sandbox directories for profiles and fake binaries.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// Owned temporary directory removed on drop.
pub struct Sandbox {
    root: PathBuf,
    config: PathBuf,
}

impl Sandbox {
    /// Creates a unique sandbox with an empty `config` subdirectory.
    pub fn new() -> Self {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let root =
            std::env::temp_dir().join(format!("corvnox-ssh-test-{}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let config = root.join("config");
        fs::create_dir_all(&config).expect("create sandbox config");
        Self { root, config }
    }

    /// Sandbox root directory.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Profile configuration directory.
    pub fn config(&self) -> &Path {
        &self.config
    }

    /// Writes a profile file under the sandbox config directory.
    pub fn write_config(&self, name: &str, content: &str) {
        fs::write(self.config.join(name), content).expect("write profile");
    }

    /// Writes a non-profile file under the sandbox root.
    pub fn write_file(&self, name: &str, content: &str) -> PathBuf {
        let path = self.root.join(name);
        fs::write(&path, content).expect("write file");
        path
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// Marks a file executable on Unix; no-op elsewhere.
pub(super) fn make_executable(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = fs::metadata(path).expect("metadata").permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(path, permissions).expect("chmod");
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
}

impl Default for Sandbox {
    fn default() -> Self {
        Self::new()
    }
}
