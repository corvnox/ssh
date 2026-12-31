// SPDX-License-Identifier: GPL-3.0-or-later

//! Profile schema, validation and bounded loading from `*.toml` files.

mod bounds;
mod error;
mod forwarding;
mod load;
mod model;
mod name;
mod syntax;

pub use error::ProfileError;
pub use forwarding::{ForwardKind, Forwarding};
pub use load::{Profiles, load_profiles, load_profiles_from, profiles_dir};
pub use model::Profile;

pub(crate) use syntax::{FieldError, validate_loaded};
