// Copyright (C) 2026 lnn882700-code
// SPDX-License-Identifier: GPL-3.0-only
// Additional attribution terms under GPL-3.0
// Section 7(b) apply. See NOTICE.

use oclunex::{Policy, Report};
fn main() {
    let error = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "PRIVATE");
    println!(
        "{}",
        Report::io_error(&error).restrict(Policy::MINIMAL).json()
    );
}
