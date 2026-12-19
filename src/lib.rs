//! Produce bounded summaries locally. Only share a reviewed result.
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
