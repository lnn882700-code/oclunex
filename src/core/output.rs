// Copyright (C) 2026 lnn882700-code
// SPDX-License-Identifier: GPL-3.0-only
// Additional attribution terms under GPL-3.0
// Section 7(b) apply. See NOTICE.

use super::{Report, Summary};
use std::fmt::{self, Display, Formatter};
#[derive(Debug)]
pub struct Json<'a>(pub(super) &'a Report);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Value {
    Word(&'static str),
    Number(u64),
    Flag(bool),
    Mode(u32),
}
impl Report {
    pub fn visit<E>(
        &self,
        mut add: impl FnMut(&'static str, Value) -> Result<(), E>,
    ) -> Result<(), E> {
        use Value::*;
        add("schema", Number(1))?;
        match self.0 {
            Summary::File {
                kind,
                readonly,
                mode,
                size,
            } => {
                add("report", Word("metadata"))?;
                add("kind", Word(kind))?;
                if let Some(ro) = readonly {
                    add("readonly", Flag(ro))?
                }
                if let Some(m) = mode {
                    add("permissions", Mode(m))?
                }
                if let Some(v) = size {
                    add("size_band", Word(v))?
                }
            }
            Summary::Diagnostic(i, n) => {
                add("report", Word("diagnostic"))?;
                add("issue", Word(i.label()))?;
                if let Some(n) = n {
                    add("line", Number(n.into()))?
                }
            }
            Summary::Remote(t) => {
                add("report", Word("remote"))?;
                if let Some(t) = t {
                    add("transport", Word(t.label()))?
                }
            }
            #[cfg(feature = "git")]
            Summary::Diff {
                files,
                added,
                removed,
                binary,
            } => {
                add("report", Word("diff"))?;
                add("files", Number(files))?;
                add("added", Number(added))?;
                add("removed", Number(removed))?;
                add("binary", Number(binary))?
            }
            #[cfg(feature = "json")]
            Summary::Build {
                success,
                errors,
                warnings,
            } => {
                add("report", Word("build"))?;
                add("success", Flag(success))?;
                add("errors", Number(errors))?;
                add("warnings", Number(warnings))?
            }
            #[cfg(feature = "security")]
            Summary::Review {
                credential,
                private_key,
                userinfo,
                controls,
            } => {
                add("report", Word("review"))?;
                add("credential_hint", Flag(credential))?;
                add("private_key_hint", Flag(private_key))?;
                add("userinfo_hint", Flag(userinfo))?;
                add("controls", Flag(controls))?
            }
        }
        Ok(())
    }
    fn render(&self, f: &mut Formatter<'_>, json: bool) -> fmt::Result {
        let q = if json { "\"" } else { "" };
        let mut separator = "";
        if json {
            f.write_str("{")?;
        }
        self.visit(|key, v| {
            write!(f, "{separator}{q}{key}{q}:{}", if json { "" } else { " " })?;
            separator = if json { "," } else { "\n" };
            match v {
                Value::Word(w) if w.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') => {
                    write!(f, "{q}{w}{q}")
                }
                Value::Word(_) => Err(fmt::Error),
                Value::Number(n) => write!(f, "{n}"),
                Value::Flag(b) => write!(f, "{b}"),
                Value::Mode(m) => write!(f, "{q}0o{m:03o}{q}"),
            }
        })?;
        if json {
            f.write_str("}")?;
        }
        Ok(())
    }
}
impl Display for Report {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.render(f, false)
    }
}
impl Display for Json<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.0.render(f, true)
    }
}
