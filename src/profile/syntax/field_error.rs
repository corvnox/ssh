// SPDX-License-Identifier: GPL-3.0-or-later

//! Field-level validation error without echoing the rejected value.

/// A rejected field name and static reason; the input value is never stored.
pub(crate) struct FieldError {
    field: &'static str,
    reason: &'static str,
}

impl FieldError {
    pub(super) fn new(field: &'static str, reason: &'static str) -> Self {
        Self { field, reason }
    }

    pub(crate) fn field(&self) -> &'static str {
        self.field
    }

    pub(crate) fn reason(&self) -> &'static str {
        self.reason
    }
}
