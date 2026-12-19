// Copyright (C) 2026 lnn882700-code
// SPDX-License-Identifier: GPL-3.0-only
// Additional attribution terms under GPL-3.0
// Section 7(b) apply. See NOTICE.

use crate::{Issue, Policy, Report, Value, core::Summary};
use serde::{Deserialize, Serialize, Serializer, ser::SerializeMap};
impl Serialize for Report {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut map = s.serialize_map(None)?;
        self.visit(|k, v| match v {
            Value::Number(n) => map.serialize_entry(k, &n),
            Value::Flag(b) => map.serialize_entry(k, &b),
            Value::Mode(n) => map.serialize_entry(k, &format_args!("0o{n:03o}")),
            Value::Word(w) => map.serialize_entry(k, w),
        })?;
        map.end()
    }
}
fn object<'a, T: Deserialize<'a>>(input: &'a [u8]) -> Result<T, Issue> {
    let text = std::str::from_utf8(input).map_err(|_| Issue::Syntax)?;
    if !text.trim_start().starts_with('{') {
        return Err(Issue::Syntax);
    }
    serde_json::from_str(text).map_err(|_| Issue::Syntax)
}
pub fn diagnostic(input: &[u8], policy: Policy) -> Result<Report, Issue> {
    #[derive(Deserialize)]
    struct Input {
        issue: String,
        line: Option<u32>,
    }
    if input.len() > 65536 {
        return Err(Issue::Limit);
    }
    let d: Input = object(input)?;
    Ok(Report::location(
        Issue::parse(&d.issue).ok_or(Issue::Syntax)?,
        d.line.unwrap_or_default(),
        policy,
    ))
}
pub const MAX_BUILD: usize = 16 * 1024 * 1024;
pub const MAX_RECORD: usize = 1024 * 1024;
#[derive(Deserialize)]
struct Message {
    level: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Reason {
    CompilerMessage,
    CompilerArtifact,
    BuildScriptExecuted,
    BuildFinished,
}
#[derive(Deserialize)]
struct Event {
    reason: Reason,
    message: Option<Message>,
    success: Option<bool>,
}
pub fn cargo(input: &[u8]) -> Result<Report, Issue> {
    cargo_reader(input)
}
pub fn cargo_reader(input: impl std::io::BufRead) -> Result<Report, Issue> {
    let (mut errors, mut warnings, mut done) = (0, 0, None);
    super::records(input, b'\n', MAX_BUILD, MAX_RECORD, |line| {
        if done.is_some() {
            return Err(Issue::Syntax);
        }
        let event = object::<Event>(line)?;
        match event.reason {
            Reason::BuildFinished => done = Some(event.success.ok_or(Issue::Syntax)?),
            Reason::CompilerMessage => match event.message.ok_or(Issue::Syntax)?.level.as_str() {
                "error" | "ice" => errors += 1,
                "warning" => warnings += 1,
                "help" | "note" | "failure-note" => (),
                _ => return Err(Issue::Syntax),
            },
            Reason::CompilerArtifact | Reason::BuildScriptExecuted => (),
        }
        Ok(())
    })?;
    let success = done.ok_or(Issue::Syntax)?;
    if success && errors != 0 {
        return Err(Issue::Syntax);
    }
    Ok(Report(Summary::Build {
        success,
        errors,
        warnings,
    }))
}
