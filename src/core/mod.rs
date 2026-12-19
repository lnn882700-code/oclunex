// Copyright (C) 2026 lnn882700-code
// SPDX-License-Identifier: GPL-3.0-only
// Additional attribution terms under GPL-3.0
// Section 7(b) apply. See NOTICE.

//! Shared policy, fixed vocabulary and report encoding.
use std::{fmt, fs::Metadata, io::ErrorKind};
mod output;
pub use output::{Json, Value};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Policy {
    pub line: bool,
    pub permissions: bool,
    pub size_band: bool,
    pub transport: bool,
}
impl Policy {
    pub const MINIMAL: Self = Self {
        line: false,
        permissions: false,
        size_band: false,
        transport: false,
    };
    pub const SUPPORT: Self = Self {
        line: true,
        permissions: true,
        size_band: true,
        transport: true,
    };
}
macro_rules! labels{
($name:ident,$($k:ident=>$v:literal),+ $(,)?)=>{
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum $name{$($k),+}
impl $name{
pub fn label(self)->&'static str{match self{$(Self::$k=>$v),+}}
pub fn parse(s:&str)->Option<Self>{match s{$($v=>Some(Self::$k),)+ _=>None}}
}
}}
labels!(Issue,Arguments=>"arguments",NotFound=>"not_found",PermissionDenied=>"permission_denied",Read=>"read",Syntax=>"syntax",Limit=>"limit",Other=>"other");
labels!(Transport,Https=>"https",Http=>"http",Ssh=>"ssh",Git=>"git",File=>"file",Other=>"other");
impl From<ErrorKind> for Issue {
    fn from(k: ErrorKind) -> Self {
        match k {
            ErrorKind::NotFound => Self::NotFound,
            ErrorKind::PermissionDenied => Self::PermissionDenied,
            ErrorKind::InvalidInput => Self::Arguments,
            ErrorKind::InvalidData | ErrorKind::UnexpectedEof => Self::Read,
            _ => Self::Other,
        }
    }
}
impl fmt::Display for Issue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}
impl std::error::Error for Issue {}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Summary {
    File {
        kind: &'static str,
        readonly: Option<bool>,
        mode: Option<u32>,
        size: Option<&'static str>,
    },
    Diagnostic(Issue, Option<u32>),
    Remote(Option<Transport>),
    #[cfg(feature = "git")]
    Diff {
        files: u64,
        added: u64,
        removed: u64,
        binary: u64,
    },
    #[cfg(feature = "json")]
    Build {
        success: bool,
        errors: u64,
        warnings: u64,
    },
    #[cfg(feature = "security")]
    Review {
        credential: bool,
        private_key: bool,
        userinfo: bool,
        controls: bool,
    },
}
/// Only a closed set of facts is retained. No raw user strings.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
pub struct Report(pub(crate) Summary);
impl Report {
    pub fn file(m: &Metadata) -> Self {
        Self::metadata(m, Policy::MINIMAL)
    }
    /// Use symlink_metadata to avoid following the final link.
    pub fn metadata(m: &Metadata, p: Policy) -> Self {
        let kind = if m.is_symlink() {
            "symlink"
        } else if m.is_file() {
            "file"
        } else if m.is_dir() {
            "directory"
        } else {
            "other"
        };
        let show = p.permissions && !m.is_symlink();
        #[cfg(unix)]
        let mode = {
            use std::os::unix::fs::PermissionsExt;
            show.then(|| m.permissions().mode() & 0o7777)
        };
        #[cfg(not(unix))]
        let mode = None;
        Self(Summary::File {
            kind,
            mode,
            readonly: show.then(|| m.permissions().readonly()),
            size: (m.is_file() && p.size_band).then(|| bucket(m.len())),
        })
    }
    /// A positive line explicitly requests disclosure.
    pub fn diagnostic(issue: Issue, line: u32) -> Self {
        Self::location(issue, line, Policy::SUPPORT)
    }
    pub fn location(issue: Issue, line: u32, p: Policy) -> Self {
        Self(Summary::Diagnostic(
            issue,
            (p.line && line != 0).then_some(line),
        ))
    }
    pub fn io_error(e: &std::io::Error) -> Self {
        Self::diagnostic(e.kind().into(), 0)
    }
    pub fn transport(t: Transport) -> Self {
        Self(Summary::Remote(Some(t)))
    }
    pub fn remote(s: &str) -> Self {
        Self::remote_with(s, Policy::SUPPORT)
    }
    /// Classify a prefix only. This does not validate the URL.
    pub fn remote_with(s: &str, p: Policy) -> Self {
        if !p.transport {
            return Self(Summary::Remote(None));
        }
        use Transport::*;
        for t in [Https, Http, Ssh, Git, File] {
            let key = t.label();
            if s.get(..key.len())
                .is_some_and(|x| x.eq_ignore_ascii_case(key))
                && s[key.len()..].starts_with("://")
            {
                return Self::transport(t);
            }
        }
        Self::transport(Other)
    }
    /// Can remove optional fields, never restore them. Counts and flags are retained.
    pub fn restrict(mut self, p: Policy) -> Self {
        match &mut self.0 {
            Summary::File {
                size,
                mode,
                readonly,
                ..
            } => {
                if !p.permissions {
                    *mode = None;
                    *readonly = None
                }
                if !p.size_band {
                    *size = None
                }
            }
            Summary::Remote(t) if !p.transport => *t = None,
            Summary::Diagnostic(_, n) if !p.line => *n = None,
            _ => {}
        }
        self
    }
    pub fn json(&self) -> Json<'_> {
        Json(self)
    }
}
fn bucket(n: u64) -> &'static str {
    match n {
        0 => "empty",
        1..=1023 => "lt_1_kib",
        1024..=1048575 => "kib",
        1048576..=1073741823 => "mib",
        _ => "ge_1_gib",
    }
}
#[test]
fn bands() {
    for (n, v) in [
        (0, "empty"),
        (1023, "lt_1_kib"),
        (1024, "kib"),
        (1048576, "mib"),
        (1073741824, "ge_1_gib"),
    ] {
        assert_eq!(bucket(n), v)
    }
}
