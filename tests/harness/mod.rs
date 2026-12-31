// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared integration-test harness wiring.

mod cli;
mod fake_ssh;
mod profiles;
mod sandbox;

pub use cli::run_cli;
pub use fake_ssh::{FakeSsh, install_fake_ssh};
pub use profiles::{MINIMAL_PROFILE, VALID_PROFILE};
pub use sandbox::Sandbox;
