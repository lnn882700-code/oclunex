// Copyright (C) 2026 lnn882700-code
// SPDX-License-Identifier: GPL-3.0-only
// Additional attribution terms under GPL-3.0
// Section 7(b) apply. See NOTICE.

//! Optional development tools. Git and Cargo can be selected separately.
#[cfg(feature = "git")]
pub mod git;
#[cfg(feature = "git")]
pub use git::MAX as MAX_DIFF_BYTES;
#[cfg(feature = "json")]
pub mod structured;
use crate::Issue;
use std::io::{BufRead, ErrorKind};
// Borrow whole records. Copy only a record spanning more than one block.
fn records(
    mut input: impl BufRead,
    delimiter: u8,
    total: usize,
    max: usize,
    mut visit: impl FnMut(&[u8]) -> Result<(), Issue>,
) -> Result<(), Issue> {
    let mut remaining = total;
    let mut scratch = Vec::new();
    loop {
        let data = match input.fill_buf() {
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(_) => return Err(Issue::Read),
            Ok(bytes) => bytes,
        };
        if data.is_empty() {
            break;
        }
        remaining = remaining.checked_sub(data.len()).ok_or(Issue::Limit)?;
        let used = data.len();
        let mut rest = data;
        while let Some(i) = rest.iter().position(|&b| b == delimiter) {
            if i > max - scratch.len() {
                return Err(Issue::Limit);
            }
            if scratch.is_empty() {
                visit(&rest[..i])?;
            } else {
                scratch.extend_from_slice(&rest[..i]);
                visit(&scratch)?;
                scratch.clear();
            }
            rest = &rest[i + 1..];
        }
        if rest.len() > max - scratch.len() {
            return Err(Issue::Limit);
        }
        scratch.extend_from_slice(rest);
        input.consume(used);
    }
    if !scratch.is_empty() {
        if delimiter != b'\n' {
            return Err(Issue::Syntax);
        }
        visit(&scratch)?;
    }
    Ok(())
}
