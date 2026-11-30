# Praxis

**Praxis** is an open-source, local-first professional profile and opportunity intelligence platform.

Instead of forcing you through lengthy forms, Praxis lets you introduce yourself with your existing resumes (PDF or DOCX) and LinkedIn PDF exports, extracts structured information locally on your device, preserves original documents, and helps you maintain one consolidated, user-confirmed professional profile.

## Phase 1 Capabilities

- **100% local & offline:** No Docker, no mandatory internet connection, no external AI APIs, no account registration.
- **Multi-resume management:** Upload multiple PDF and DOCX resumes (plus LinkedIn PDF exports) associated with **one** consolidated professional profile. Original binary documents are preserved locally.
- **Local deterministic parsing:** Extracts personal details, career history, education, and skills/certifications locally while distinguishing explicit vs. inferred data and recording confidence scores.
- **Non-destructive conflict preservation:** When multiple documents disagree, Praxis never silently overwrites existing data — both source values are preserved for your explicit review.
- **Complete data ownership:** Local SQLite database + local document vault inside your OS application data directory, with one-click ZIP backup & restore, full JSON and Markdown profile exports, and original document export.

## Technology Stack

- **Desktop:** Tauri 2
- **Frontend:** React, Vite, TypeScript
- **Backend:** Rust (decoupled core domain engine)
- **Database:** Local SQLite (bundled)

## Building from Source

### Prerequisites
- Rust toolchain (stable)
- Node.js 20+ and npm
- Platform WebView dependencies (Windows WebView2 is pre-installed on Windows 10/11; Linux requires `libwebkit2gtk-4.1-dev`)

### Commands

```bash
npm install
npm run typecheck
npm test
cargo test --manifest-path src-tauri/Cargo.toml

# Run desktop app in development mode
npm run tauri:dev

# Build native installer
npm run tauri:build
```

> **Platform note:** Windows is the primary verified development and testing platform for Phase 1. macOS and Linux builds are configured in CI and structured for cross-platform support, but have not yet undergone full manual platform QA.

## Documentation

- [Architecture & 5-Layer Data Model](docs/architecture/architecture.md)
- [Contributing Guidelines](CONTRIBUTING.md)
- [Security Policy](SECURITY.md)

## Security

Please report security vulnerabilities privately via **GitHub Private Vulnerability Reporting** (`Security` -> `Advisories` -> `Report a vulnerability`). Never open public issues for security bugs.

## License

**Pending approval.** An open-source license has not yet been finalized for Praxis. All rights are reserved until a license is formally approved and added to this repository.
