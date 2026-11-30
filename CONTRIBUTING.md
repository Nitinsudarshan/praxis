# Contributing to Praxis

Thank you for your interest in contributing to **Praxis**.

## Development Principles

- **Local-first & offline by default:** Core features must work without internet access, Docker, or mandatory external AI APIs.
- **Privacy first:** Never log personal information (names, emails, phones, resume contents) and never commit test fixtures containing real personal data.
- **Cross-platform paths:** Always use OS-appropriate application data directories — never hardcode OS-specific paths.
- **No silent overwrites:** Multi-source data should preserve attribution and surface conflicts for user review.

## Local Verification Before Submitting a PR

```bash
npm ci
npm run typecheck
npm test
npm run build
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
```

## Security Issues

Do **not** open public issues or pull requests for security vulnerabilities. Use GitHub Private Vulnerability Reporting instead (see [SECURITY.md](SECURITY.md)).
