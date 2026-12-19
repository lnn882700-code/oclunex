// Copyright (C) 2026 lnn882700-code
// SPDX-License-Identifier: GPL-3.0-only
// Additional attribution terms under GPL-3.0
// Section 7(b) apply. See NOTICE.

#![forbid(unsafe_code)]
use oclunex::{Issue, Policy, Report};
use std::{
    io::{self, Read, Write},
    process::ExitCode,
};
fn help() -> String {
    let mut text = String::from(
        "Oclunex · local summaries\noclunex [--json] [--support] metadata FILE\noclunex [--json] remote\n",
    );
    #[cfg(feature = "security")]
    text.push_str("oclunex [--json] review (signals only, 64 KiB)\n");
    #[cfg(feature = "git")]
    text.push_str("oclunex [--json] git (numstat -z)\n");
    #[cfg(feature = "json")]
    text.push_str("oclunex [--json] cargo\noclunex [--json] [--support] diagnostic\n");
    text.push_str("Check producer status. Only share a reviewed summary.");
    text
}
fn read() -> Result<Vec<u8>, Issue> {
    let mut data = Vec::new();
    io::stdin()
        .lock()
        .take(65537)
        .read_to_end(&mut data)
        .map_err(|_| Issue::Read)?;
    if data.len() > 65536 {
        Err(Issue::Limit)
    } else {
        Ok(data)
    }
}
fn run(json: &mut bool) -> Result<Option<Report>, Issue> {
    let mut args = std::env::args_os().skip(1);
    let mut support = false;
    let cmd = loop {
        match args.next().as_deref().and_then(|v| v.to_str()) {
            Some("--json") if !*json => *json = true,
            Some("--support") if !support => support = true,
            Some("--help" | "-h") => return Ok(None),
            Some(s) => break s.to_owned(),
            None => return Err(Issue::Arguments),
        }
    };
    let p = if support {
        Policy::SUPPORT
    } else {
        Policy::MINIMAL
    };
    let result = if cmd == "metadata" {
        let path = args.next().ok_or(Issue::Arguments)?;
        if args.next().is_some() {
            return Err(Issue::Arguments);
        }
        let m = std::fs::symlink_metadata(path).map_err(|e| Issue::from(e.kind()))?;
        Report::metadata(&m, p)
    } else {
        if args.next().is_some() || support && cmd != "diagnostic" {
            return Err(Issue::Arguments);
        }
        match cmd.as_str() {
            #[cfg(feature = "git")]
            "git" => Report::git_reader(io::stdin().lock())?,
            #[cfg(feature = "security")]
            "review" => Report::review(std::str::from_utf8(&read()?).map_err(|_| Issue::Syntax)?)?,
            "remote" => {
                let data = read()?;
                let s = std::str::from_utf8(&data).map_err(|_| Issue::Syntax)?;
                let url = s
                    .strip_suffix("\r\n")
                    .or_else(|| s.strip_suffix('\n'))
                    .unwrap_or(s);
                if url.is_empty() || url.contains(char::is_control) {
                    return Err(Issue::Syntax);
                }
                Report::remote(url)
            }
            #[cfg(feature = "json")]
            "cargo" => oclunex::structured::cargo_reader(io::stdin().lock())?,
            #[cfg(feature = "json")]
            "diagnostic" => oclunex::structured::diagnostic(&read()?, p)?,
            _ => return Err(Issue::Arguments),
        }
    };
    Ok(Some(result))
}
fn main() -> ExitCode {
    let mut json = false;
    let result = run(&mut json);
    let render = |r: Report| {
        if json {
            r.json().to_string()
        } else {
            r.to_string()
        }
    };
    let out = match result {
        Ok(Some(r)) => render(r),
        Ok(None) => help(),
        Err(e) => {
            let _ = writeln!(io::stderr().lock(), "{}", render(Report::diagnostic(e, 0)));
            return ExitCode::from(if e == Issue::Arguments { 2 } else { 1 });
        }
    };
    if writeln!(io::stdout().lock(), "{out}").is_err() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
