// Copyright (C) 2026 lnn882700-code
// SPDX-License-Identifier: GPL-3.0-only
// Additional attribution terms under GPL-3.0
// Section 7(b) apply. See NOTICE.

use oclunex::{Issue, Policy, Report};
#[test]
fn policies() {
    let m = std::fs::symlink_metadata("Cargo.toml").unwrap();
    for i in 0..16 {
        let p = Policy {
            line: i & 1 != 0,
            permissions: i & 2 != 0,
            size_band: i & 4 != 0,
            transport: i & 8 != 0,
        };
        let f = Report::metadata(&m, p);
        assert_eq!(f.to_string().contains("size_band"), p.size_band);
        assert_eq!(f.to_string().contains("readonly"), p.permissions);
        assert_eq!(
            Report::location(Issue::Read, 77, p)
                .to_string()
                .contains("77"),
            p.line
        );
        assert_eq!(
            Report::remote_with("https://PRIVATE@host", p)
                .to_string()
                .contains("https"),
            p.transport
        );
        for r in [
            f,
            Report::location(Issue::Read, 77, p),
            Report::remote_with("ssh://PRIVATE@host", p),
        ] {
            assert_eq!(r.restrict(p), r);
            let min = r.restrict(Policy::MINIMAL);
            assert_eq!(min.restrict(Policy::SUPPORT), min);
            assert!(!format!("{r:?}{r}{}", r.json()).contains("PRIVATE"));
        }
    }
}
#[test]
fn core_only() {
    assert_eq!(
        Report::remote("HTTPS://PRIVATE@host").json().to_string(),
        r#"{"schema":1,"report":"remote","transport":"https"}"#
    );
    assert_eq!(
        Report::io_error(&std::io::Error::other("PRIVATE")),
        Report::diagnostic(Issue::Other, 0)
    );
}
#[test]
fn stop_on_error() {
    let mut calls = 0;
    assert!(
        Report::remote("x")
            .visit(|_, _| {
                calls += 1;
                Err(())
            })
            .is_err()
    );
    assert_eq!(calls, 1);
}
#[cfg(feature = "security")]
mod security {
    use super::*;
    use oclunex::security::{Private, screening::inspect, terminal};
    #[test]
    fn credentials() {
        for s in [
            "12:30 password=PRIVATE",
            "pwd=PRIVATE",
            "id=1 TOKEN = x",
            "DB_PASSWORD=x",
            "clientSecret: x",
            "CONTRASEÑA=x",
            "https://host/?access_token=x",
            "Bearer x",
            "ghp_x",
            "api_key=x",
            "passphrase=x",
        ] {
            assert!(inspect(s).unwrap().credential, "{s}");
            assert!(!Report::review(s).unwrap().to_string().contains("PRIVATE"));
        }
        for s in ["nonsecret=blue", "notoken=0", "ordinary", "secretary: x"] {
            assert!(!inspect(s).unwrap().any());
        }
        assert!(inspect("https://x@y").unwrap().userinfo);
        assert!(
            inspect("-----BEGIN OPENSSH PRIVATE KEY-----")
                .unwrap()
                .private_key
        );
    }
    #[test]
    fn controls() {
        for s in ["a\rb", "\r", "\r\r\n", "\u{202e}", "\u{1b}", "\u{ad}"] {
            assert!(inspect(s).unwrap().controls);
        }
        assert!(!inspect("a\r\nb\t").unwrap().controls);
        assert!(terminal::bounded("\né", 3).is_none());
        assert!(inspect(&"a".repeat(65536)).is_ok());
        assert_eq!(inspect(&"a".repeat(65537)), Err(Issue::Limit));
    }
    #[test]
    fn unicode() {
        let all: String = (0..=0x10ffff).filter_map(char::from_u32).collect();
        let out = terminal::field(&all);
        assert!(!out.contains(terminal::needs_escape));
        assert_eq!(terminal::field(&out), out);
    }
    #[test]
    fn wrapper() {
        let p = Private::new("PRIVATE");
        assert_eq!(format!("{p}/{p:?}"), "[REDACTED]/[REDACTED]");
        assert_eq!(*p.expose(), "PRIVATE");
        assert_eq!(p.into_inner(), "PRIVATE");
    }
}
#[cfg(feature = "git")]
mod git {
    use super::*;
    use std::io::BufReader;
    #[test]
    fn chunks() {
        let data = b"1\t2\t\0old\0new\0-\t-\tPRIVATE\0";
        let r = Report::git(data).unwrap();
        assert_eq!(
            r.json().to_string(),
            r#"{"schema":1,"report":"diff","files":2,"added":1,"removed":2,"binary":1}"#
        );
        for width in 1..=data.len() {
            assert_eq!(
                Report::git_reader(BufReader::with_capacity(width, &data[..])),
                Ok(r)
            );
        }
    }
    #[test]
    fn reject() {
        for b in [
            &b"1\t0\tx"[..],
            b"0\t0\t\0",
            b"0\t0\t\0x\0",
            b"-\t0\tx\0",
            b"\0",
            b"18446744073709551615\t0\tx\x001\t0\ty\0",
        ] {
            assert!(Report::git(b).is_err());
            assert!(Report::git_reader(b).is_err());
        }
        assert_eq!(
            Report::git(&vec![0; oclunex::MAX_DIFF_BYTES + 1]),
            Err(Issue::Limit)
        );
    }
    #[test]
    fn arbitrary_bytes() {
        let mut seed = 13u32;
        for i in 0..20000 {
            let data: Vec<_> = (0..i % 100)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    (seed >> 24) as u8
                })
                .collect();
            assert_eq!(Report::git(&data).ok(), Report::git_reader(&data[..]).ok());
        }
    }
}
#[cfg(feature = "json")]
mod json {
    use super::*;
    use oclunex::developer::structured::*;
    #[test]
    fn diagnostic_policy() {
        for p in [Policy::MINIMAL, Policy::SUPPORT] {
            let r = diagnostic(br#"{"issue":"read","line":88,"context":"PRIVATE"}"#, p).unwrap();
            assert_eq!(r.to_string().contains("88"), p.line);
            assert!(!r.to_string().contains("PRIVATE"));
            assert_eq!(
                serde_json::to_value(r).unwrap(),
                serde_json::from_str::<serde_json::Value>(&r.json().to_string()).unwrap()
            );
        }
        assert!(diagnostic(br#"{"issue":"read","issue":"other"}"#, Policy::MINIMAL).is_err());
    }
    #[test]
    fn events() {
        let data = concat!(
            r#"{"reason":"compiler-message","message":{"level":"warning","rendered":"PRIVATE"}}"#,
            "\n",
            r#"{"reason":"build-finished","success":true}"#
        )
        .as_bytes();
        let report = cargo(data).unwrap();
        assert!(report.to_string().contains("warnings: 1"));
        assert!(!report.to_string().contains("PRIVATE"));
        for width in 1..=data.len() {
            assert_eq!(
                cargo_reader(std::io::BufReader::with_capacity(width, data)),
                Ok(report)
            );
        }
        assert!(cargo(&data[..data.len() - 1]).is_err());
        assert_eq!(cargo(&vec![0; MAX_RECORD + 1]), Err(Issue::Limit));
    }
    #[test]
    fn mutations() {
        let mut seed = 7u32;
        for i in 0..50000 {
            let mut b = if i % 2 == 0 {
                br#"{"issue":"read","line":12,"path":"PRIVATE"}"#.to_vec()
            } else {
                br#"{"reason":"build-finished","success":true,"path":"PRIVATE"}"#.to_vec()
            };
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let pos = seed as usize % b.len();
            b[pos] = (seed >> 24) as u8;
            for r in [diagnostic(&b, Policy::SUPPORT), cargo(&b)]
                .into_iter()
                .flatten()
            {
                assert!(!r.json().to_string().contains("PRIVATE"));
            }
        }
    }
}
