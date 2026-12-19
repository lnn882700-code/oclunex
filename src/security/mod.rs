// Copyright (C) 2026 lnn882700-code
// SPDX-License-Identifier: GPL-3.0-only
// Additional attribution terms under GPL-3.0
// Section 7(b) apply. See NOTICE.

//! Optional local screening, terminal escaping and masked display.
pub mod screening;
pub mod terminal;
use crate::{Issue, Report, core::Summary};
use std::fmt;
/// Masks formatting only. Does not erase or encrypt memory.
pub struct Private<T>(T);
impl<T> Private<T> {
    pub fn new(v: T) -> Self {
        Self(v)
    }
    pub fn expose(&self) -> &T {
        &self.0
    }
    pub fn into_inner(self) -> T {
        self.0
    }
}
impl<T> fmt::Display for Private<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}
impl<T> fmt::Debug for Private<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
impl Report {
    pub fn review(s: &str) -> Result<Self, Issue> {
        let screening::Hints {
            credential,
            private_key,
            userinfo,
            controls,
        } = screening::inspect(s)?;
        Ok(Self(Summary::Review {
            credential,
            private_key,
            userinfo,
            controls,
        }))
    }
}
