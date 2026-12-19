
# oclunex

[![CI](https://github.com/lnn882700-code/oclunex/actions/workflows/ci.yml/badge.svg)](https://github.com/lnn882700-code/oclunex/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/rust-2024-orange)
![Version](https://img.shields.io/badge/version-0.5.0-blue)
[![License](https://img.shields.io/badge/license-GPL--3.0--only-blue)](LICENSE)
[![Security](https://img.shields.io/badge/security-policy-green)](https://github.com/lnn882700-code/oclunex/security/policy)

**Protect what matters. Reveal only what's necessary.**

Oclunex is a lightweight, modular Rust library designed to minimize
sensitive information exposure across security and software development
workflows.

It provides privacy-oriented reporting, credential indicators,
terminal protection and developer tools through a shared core
and independently selectable features.

## overview

Oclunex helps developers and security teams prepare technical information
for troubleshooting, collaboration and reporting while reducing
unnecessary data exposure.

Reports are generated from explicitly permitted fields, limiting
the amount of original information retained in the output.

All processing takes place locally.

## key features

- Privacy-oriented architecture.
- Local data processing.
- Credential and sensitive information indicators.
- Terminal control character escaping.
- Configurable disclosure policies.
- Git change summaries.
- Cargo build diagnostics.
- Structured JSON reporting.
- Bounded input processing.
- Incremental record processing.
- Optional command-line interface.
- Zero external dependencies for the core library.
- Independently selectable security and developer features.

## architecture

Oclunex is organized into four main components.

| module | responsibility |
|--------|----------------|
| `core` | Privacy policies, error categories, metadata and reporting |
| `security` | Credential indicators, terminal protection and masked values |
| `developer` | Git integration, Cargo diagnostics and structured data |
| `cli` | Command-line interface and input/output management |

The core remains available across all configurations.
Optional components can be enabled according to project requirements.

## security

The security module provides defensive utilities for handling
potentially sensitive information.

### capabilities

- Credential-like assignment detection.
- Private key header detection.
- URL user information indicators.
- Terminal control character detection.
- Selected invisible Unicode character escaping.
- Sensitive value masking through Display and Debug.
- Configurable information disclosure.

### example

```rust
use oclunex::security::{Private, screening, terminal};

fn main() {
    let value = Private::new("example-value");

    println!("{}", value);

    let result = screening::inspect("password=example").unwrap();

    assert!(result.credential);

    let output = terminal::field("hello\nworld");

    assert_eq!(output, "hello\\nworld");
}
```

## developer tools

The developer module provides utilities for preparing technical
summaries without including unnecessary source information.

### capabilities

- Git change aggregation.
- Binary file counting.
- Rename and copy handling.
- Cargo build summaries.
- Compiler warning and error counting.
- Structured diagnostic processing.
- Incremental input processing.
- JSON serialization.

### example

```rust
use oclunex::{Report, developer::structured};

fn main() {
    let changes = Report::git(
        b"12\t4\tprivate_file.rs\0"
    ).unwrap();

    println!("{}", changes.json());

    let build = structured::cargo(
        br#"{"reason":"build-finished","success":true}"#
    ).unwrap();

    println!("{}", build.json());
}
```

## installation

Oclunex is currently available directly from this GitHub repository.

### security features

```toml
[dependencies]
oclunex = { git = "https://github.com/lnn882700-code/oclunex.git", default-features = false, features = ["security"] }
```

### developer features

```toml
[dependencies]
oclunex = { git = "https://github.com/lnn882700-code/oclunex.git", default-features = false, features = ["developer"] }
```

### full library

```toml
[dependencies]
oclunex = { git = "https://github.com/lnn882700-code/oclunex.git", default-features = false, features = ["full"] }
```

### core only

```toml
[dependencies]
oclunex = { git = "https://github.com/lnn882700-code/oclunex.git", default-features = false }
```

For reproducible builds, pin a reviewed commit using Cargo's
`rev` dependency option.

## feature matrix

| feature | functionality | external dependencies |
|---------|---------------|-----------------------|
| Core only | Essential privacy and reporting utilities | None |
| `security` | Security and privacy utilities | None |
| `git` | Git change summaries | None |
| `json` | Structured input and Cargo diagnostics | Serde and serde_json |
| `developer` | Git and JSON features | Serde and serde_json |
| `cli` | Command-line interface | Feature-dependent |
| `default` | Security, Git and CLI | None |
| `full` | All available features | Serde and serde_json |

Cargo features are additive.
Use `default-features = false` when selecting a minimal configuration.

## command-line interface

Build the complete project.

```bash
cargo build --locked --release --all-features
```

### display available commands

```bash
cargo run --locked --all-features -- --help
```

### inspect file metadata

```bash
cargo run --locked --all-features -- --json metadata Cargo.toml
```

Example output:

```json
{
  "schema": 1,
  "report": "metadata",
  "kind": "file"
}
```

### classify a remote URL

```bash
printf '%s\n' 'https://example.com/project' |
cargo run --locked --all-features -- --json remote
```

Example output:

```json
{
  "schema": 1,
  "report": "remote",
  "transport": "https"
}
```

### review synthetic input

```bash
printf '%s\n' 'password=example' |
cargo run --locked --all-features -- --json review
```

Example output:

```json
{
  "schema": 1,
  "report": "review",
  "credential_hint": true,
  "private_key_hint": false,
  "userinfo_hint": false,
  "controls": false
}
```

Use synthetic values in terminal examples.
Sensitive command-line arguments may remain in shell history.

## privacy policies

Oclunex provides configurable disclosure policies.

| policy | behavior |
|--------|----------|
| `Policy::MINIMAL` | Restricts optional information |
| `Policy::SUPPORT` | Enables additional technical information |

```rust
use oclunex::{Issue, Policy, Report};

fn main() {
    let report = Report::location(
        Issue::Read,
        42,
        Policy::MINIMAL
    );

    println!("{}", report.json());
}
```

Optional information includes file permissions, approximate
file sizes, diagnostic line numbers and transport information.

Explicitly requested aggregate counts and review indicators
remain available when restricting a report.

## resource management

Oclunex applies input limits to reduce excessive resource
consumption and supports incremental processing for Git
and Cargo records.

| input | maximum size |
|-------|--------------|
| Text review | 64 KiB |
| CLI remote input | 64 KiB |
| JSON diagnostic | 64 KiB |
| Git diff | 16 MiB |
| Cargo build output | 16 MiB |
| Individual Cargo record | 1 MiB |

Input limits do not guarantee a fixed maximum memory footprint.

## platform compatibility

The project uses GitHub Actions to test the following platforms.

| operating system | automated testing |
|------------------|-------------------|
| Linux | Enabled |
| Windows | Enabled |
| macOS | Enabled |

Some shell scripts require a POSIX-compatible environment.

## testing

### default configuration

```bash
cargo test --locked
```

### security module

```bash
cargo test --locked --no-default-features --features security
```

### developer module

```bash
cargo test --locked --no-default-features --features developer
```

### all features

```bash
cargo test --locked --all-features
```

### release configuration

```bash
cargo test --locked --release --all-features
```

### code quality

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
```

### complete verification

```bash
sh scripts/verify.sh
```

Complete verification requires Rust, Cargo, Clippy, rustfmt,
Python 3 and Git.

### benchmarks

```bash
cargo bench --locked --bench summaries
```

## continuous integration

Oclunex uses automated workflows to maintain code quality,
compatibility and dependency hygiene.

- GitHub Actions.
- Cross-platform testing.
- Feature isolation checks.
- Privacy regression tests.
- Rust formatting validation.
- Clippy static analysis.
- Documentation validation.
- CodeQL security scanning.
- Dependabot dependency updates.
- GitHub secret scanning.

## project structure

```text
oclunex/
├── .github/
│   ├── workflows/
│   │   └── ci.yml
│   └── dependabot.yml
├── benches/
├── examples/
├── scripts/
├── src/
│   ├── core/
│   ├── security/
│   ├── developer/
│   ├── cli/
│   └── lib.rs
├── tests/
├── .gitignore
├── Cargo.toml
├── Cargo.lock
├── LICENSE
└── README.md
```

## security considerations

Oclunex is designed to reduce unnecessary information exposure.

Users should be aware of the following limitations.

- Credential detection may produce false positives and false negatives.
- Masked values are not automatically encrypted or erased from memory.
- Terminal escaping preserves printable sensitive information.
- A negative screening result does not authorize disclosure.
- Aggregate information may indirectly identify a project.
- External process exit statuses must be checked independently.
- Generated reports should be reviewed before sharing.

Oclunex does not guarantee complete anonymization or protection
against every possible security threat.

Potential vulnerabilities should be reported privately through
the [security policy](https://github.com/lnn882700-code/oclunex/security/policy).

## contributing

Contributions are welcome.

1. Fork the repository.
2. Create a dedicated branch.
3. Implement and document your changes.
4. Add or update relevant tests.
5. Run the verification suite.
6. Submit a pull request.

Contributions should preserve privacy guarantees, modularity,
maintainability and resource efficiency.

## author

Created and developed by [lnn882700-code](https://github.com/lnn882700-code).

## acknowledgments

Special thanks to Xscriptor.

## attribution

Please credit both lnn882700-code and Xscriptor
when using, modifying or redistributing Oclunex.

## license

Oclunex is licensed under the GNU General Public
License v3.0 only (GPL-3.0-only).

Use synthetic data in tests and examples.

