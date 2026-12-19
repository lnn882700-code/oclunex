# security policy

## security and privacy

Oclunex is a modular Rust library designed to minimize
the exposure of sensitive information in development
and security workflows.

We encourage responsible disclosure and welcome
security reports from the community.

## supported versions

Security maintenance currently focuses on the latest
0.5.x version and the main development branch.

| version | security support |
|---------|------------------|
| 0.5.x   | supported        |
| < 0.5.0 | unsupported      |

## reporting a vulnerability

Please report suspected security vulnerabilities
privately through GitHub's private vulnerability
reporting feature.

1. Open the Security tab of this repository.
2. Select Advisories.
3. Select Report a vulnerability.
4. Submit your report privately.

Please do not disclose unresolved vulnerabilities
through public issues, discussions or pull requests.

## information to include

- A clear description of the issue.
- The affected version or commit.
- The affected module or feature.
- Operating system and Rust version.
- Minimal reproduction steps using synthetic data.
- Expected and observed behavior.
- Potential security or privacy impact.

Never include real passwords, access tokens,
private keys or confidential information.

## security scope

Relevant security concerns include:

- Unintended disclosure of sensitive information.
- Privacy policy enforcement failures.
- Unsafe terminal output.
- Input validation failures.
- Excessive resource consumption.
- Incorrect handling of untrusted data.
- Dependency and supply chain vulnerabilities.

## security limitations

Oclunex provides privacy-oriented summaries and
defensive utilities.

Credential detection is heuristic and may produce
false positives and false negatives.

Reports should be reviewed before sharing.

Oclunex does not guarantee complete anonymization,
secure memory erasure or protection against every
possible security threat.

## coordinated disclosure

Reports will be reviewed and prioritized according
to their potential impact and severity.

Please allow reasonable time for investigation
and remediation before public disclosure.

## responsible testing

Use controlled environments and synthetic data.
Only test systems and resources you are authorized
to access.

## acknowledgements

We appreciate the contributions of security
researchers and developers who help improve
the security and reliability of Oclunex.
