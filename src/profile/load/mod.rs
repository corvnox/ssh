// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded profile directory loading, parsing and diagnostics.

mod entry;
mod loader;
mod parse;
mod read;
mod root;
mod scan;
mod store;

pub use loader::{load_profiles, load_profiles_from};
pub use root::profiles_dir;
pub use store::Profiles;
