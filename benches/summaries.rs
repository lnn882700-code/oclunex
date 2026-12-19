// Copyright (C) 2026 lnn882700-code
// SPDX-License-Identifier: GPL-3.0-only
// Additional attribution terms under GPL-3.0
// Section 7(b) apply. See NOTICE.

use oclunex::{Report, screening, terminal};
use std::{hint::black_box, time::Instant};
fn run(name: &str, n: u32, mut f: impl FnMut()) {
    let start = Instant::now();
    for _ in 0..n {
        f()
    }
    println!(
        "{name}  {n} iterations  {:?}/operation",
        start.elapsed() / n
    );
}
fn main() {
    let s = "TOKEN=fake\n".repeat(90);
    run("screen 990 B", 10000, || {
        let _ = black_box(screening::inspect(black_box(&s)));
    });
    run("escape 990 B", 10000, || {
        black_box(terminal::field(black_box(&s)));
    });
    let d = b"1\t2\tfile\0".repeat(1000);
    run("git 1000 files", 1000, || {
        black_box(Report::git(black_box(&d)).unwrap().json().to_string());
    });
}
