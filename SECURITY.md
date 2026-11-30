# Security Policy

## Core Principles

1. **Local-first privacy:** No profile data, documents, or telemetry leave the user's device without explicit user consent.
2. **No PII in logs:** Application logs record operational events and error codes only — never names, email addresses, phone numbers, or document contents.
3. **No secrets in git:** Never commit API keys, credentials, private keys, or personal test resumes containing real PII.
4. **Private disclosure:** Never discuss unpatched security vulnerabilities in public issues or pull requests.

## Reporting a Vulnerability

- For the public `praxis` repository, use **GitHub Private Vulnerability Reporting** (`Security` -> `Advisories` -> `Report a vulnerability`).
- For internal issues in `praxis-dev`, report privately to the repository owner and keep details out of public channels until patched and released.
