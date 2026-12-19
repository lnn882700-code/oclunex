// Copyright (C) 2026 lnn882700-code
// SPDX-License-Identifier: GPL-3.0-only
// Additional attribution terms under GPL-3.0
// Section 7(b) apply. See NOTICE.

//! Escape selected controls for display. Printable secrets remain visible.
use std::borrow::Cow;
pub fn needs_escape(c: char) -> bool {
    c.is_control()
        || matches!(c,'\u{00ad}'|'\u{061c}'|'\u{200b}'..='\u{200f}'|'\u{2028}'..='\u{202e}'|'\u{2060}'..='\u{206f}'|'\u{feff}')
}
pub fn field(s: &str) -> Cow<'_, str> {
    bounded(s, usize::MAX).expect("escaped length exceeds address space")
}
pub fn bounded(s: &str, max: usize) -> Option<Cow<'_, str>> {
    if s.len() > max {
        return None;
    }
    if !s.contains(needs_escape) {
        return Some(Cow::Borrowed(s));
    }
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        let room = max - out.len();
        let short = match c {
            '\n' => Some("\\n"),
            '\r' => Some("\\r"),
            '\t' => Some("\\t"),
            '\0' => Some("\\0"),
            _ => None,
        };
        if let Some(v) = short {
            if v.len() > room {
                return None;
            }
            out.push_str(v)
        } else if needs_escape(c) {
            let esc = c.escape_unicode();
            if esc.len() > room {
                return None;
            }
            out.extend(esc)
        } else {
            if c.len_utf8() > room {
                return None;
            }
            out.push(c)
        }
    }
    Some(Cow::Owned(out))
}
