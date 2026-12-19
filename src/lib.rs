//! Produce bounded summaries locally. Only share a reviewed result.
// Copyright (C) 2026 lnn882700-code
// SPDX-License-Identifier: GPL-3.0-only
// Additional attribution terms under GPL-3.0
// Section 7(b) apply. See NOTICE.

#![forbid(unsafe_code)]
pub mod core;
pub use crate::core::*;
#[cfg(feature = "security")]
pub mod security;
#[cfg(feature = "security")]
pub use security::{Private, screening, terminal};
#[cfg(any(feature = "git", feature = "json"))]
pub mod developer;
#[cfg(feature = "git")]
pub use developer::MAX_DIFF_BYTES;
#[cfg(feature = "json")]
pub use developer::structured;
