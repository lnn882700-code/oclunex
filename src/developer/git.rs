// Copyright (C) 2026 lnn882700-code
// SPDX-License-Identifier: GPL-3.0-only
// Additional attribution terms under GPL-3.0
// Section 7(b) apply. See NOTICE.

use crate::{Issue, Report, core::Summary};
pub const MAX: usize = 16 * 1024 * 1024;
fn number(b: &[u8]) -> Result<u64, Issue> {
    if b.is_empty() {
        return Err(Issue::Syntax);
    }
    b.iter().try_fold(0u64, |n, c| {
        if !c.is_ascii_digit() {
            return Err(Issue::Syntax);
        }
        n.checked_mul(10)
            .and_then(|v| v.checked_add(u64::from(*c - b'0')))
            .ok_or(Issue::Limit)
    })
}
#[derive(Default)]
struct Totals {
    files: u64,
    added: u64,
    removed: u64,
    binary: u64,
    paths: u8,
}
impl Totals {
    fn push(&mut self, row: &[u8]) -> Result<(), Issue> {
        if self.paths != 0 {
            if row.is_empty() {
                return Err(Issue::Syntax);
            }
            self.paths -= 1;
            return Ok(());
        }
        let (a, b, path) = match row {
            [_, b'\t', _, b'\t', tail @ ..] => (&row[..1], &row[2..3], tail),
            _ => {
                let mut parts = row.splitn(3, |b| *b == b'\t');
                let mut next = || parts.next().ok_or(Issue::Syntax);
                (next()?, next()?, next()?)
            }
        };
        if path.is_empty() {
            self.paths = 2;
        }
        if a == b"-" && b == b"-" {
            self.binary += 1;
        } else {
            self.added = self.added.checked_add(number(a)?).ok_or(Issue::Limit)?;
            self.removed = self.removed.checked_add(number(b)?).ok_or(Issue::Limit)?;
        }
        self.files += 1;
        Ok(())
    }
    fn finish(self) -> Result<Report, Issue> {
        let Self {
            files,
            added,
            removed,
            binary,
            paths,
        } = self;
        if paths != 0 {
            return Err(Issue::Syntax);
        }
        Ok(Report(Summary::Diff {
            files,
            added,
            removed,
            binary,
        }))
    }
}
impl Report {
    pub fn git(input: &[u8]) -> Result<Self, Issue> {
        if input.len() > MAX {
            return Err(Issue::Limit);
        }
        let mut totals = Totals::default();
        if !input.is_empty() {
            let rows = input.strip_suffix(&[0]).ok_or(Issue::Syntax)?;
            for row in rows.split(|&b| b == 0) {
                totals.push(row)?;
            }
        }
        totals.finish()
    }
    pub fn git_reader(input: impl std::io::BufRead) -> Result<Self, Issue> {
        let mut totals = Totals::default();
        super::records(input, 0, MAX, MAX, |row| totals.push(row))?;
        totals.finish()
    }
}
