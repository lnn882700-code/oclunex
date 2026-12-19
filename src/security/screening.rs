// Copyright (C) 2026 lnn882700-code
// SPDX-License-Identifier: GPL-3.0-only
// Additional attribution terms under GPL-3.0
// Section 7(b) apply. See NOTICE.

//! Negative results do not authorize disclosure.
use super::terminal::needs_escape;
use crate::Issue;
pub const MAX_BYTES: usize = 65536;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hints {
    pub credential: bool,
    pub private_key: bool,
    pub userinfo: bool,
    pub controls: bool,
}
impl Hints {
    pub fn any(self) -> bool {
        self.credential || self.private_key || self.userinfo || self.controls
    }
}
pub fn inspect(s: &str) -> Result<Hints, Issue> {
    if s.len() > MAX_BYTES {
        return Err(Issue::Limit);
    }
    let mut chars = s.chars().peekable();
    let mut h = Hints::default();
    while let Some(c) = chars.next() {
        if c == '\r' && chars.peek() == Some(&'\n') {
            continue;
        }
        if !matches!(c, '\n' | '\t') && needs_escape(c) {
            h.controls = true;
            break;
        }
    }
    let lower = s.to_ascii_lowercase();
    h.credential = assignments(s, &lower);
    for text in lower.lines() {
        h.private_key |= text.contains("-----begin ") && text.contains("private key-----");
        h.credential = h.credential
            || [
                "bearer ",
                "bearer\t",
                "github_pat_",
                "ghp_",
                "glpat-",
                "xoxb-",
            ]
            .iter()
            .any(|p| text.contains(p));
        for part in text.split("://").skip(1) {
            h.userinfo |= part
                .split(|c: char| c.is_whitespace() || "/?#".contains(c))
                .next()
                .is_some_and(|a| a.contains('@'));
        }
    }
    Ok(h)
}
// ASCII case folding preserves byte offsets, including non-ASCII input.
fn assignments(original: &str, folded: &str) -> bool {
    let mut offset = 0;
    for fragment in folded.split_inclusive(['=', ':']) {
        let start = offset;
        offset += fragment.len();
        let Some(left) = fragment.strip_suffix(['=', ':']) else {
            break;
        };
        let left = left.trim_end_matches(|c: char| c.is_whitespace() || matches!(c, '"' | '\''));
        for suffix in [
            "token",
            "password",
            "passwd",
            "pwd",
            "api_key",
            "api-key",
            "apikey",
            "secret",
            "access_key",
            "authorization",
            "private_key",
            "privatekey",
            "secret_key",
            "passphrase",
            "contraseña",
            "contraseÑa",
            "contrasena",
            "set-cookie",
            "cookie",
            "accesskey",
        ] {
            if let Some(prefix) = left.strip_suffix(suffix) {
                let pos = start + prefix.len();
                if prefix
                    .chars()
                    .next_back()
                    .is_none_or(|c| !c.is_alphanumeric())
                    || (original.as_bytes()[pos].is_ascii_uppercase()
                        && original[..pos].ends_with(|c: char| c.is_ascii_lowercase()))
                {
                    return true;
                }
            }
        }
    }
    false
}
