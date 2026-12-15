# Technology stack

## Backend
- Rust (edition 2021)
- Tokio for asynchronous scheduling
- Axum for authenticated REST API
- Reqwest for outbound HTTP
- Serde for serialization
- SQLx with PostgreSQL for persistence
- Tracing for structured logs
- Lettre for email reporting

## Frontend
- React
- TypeScript
- Tailwind CSS

## Operations
- Windows and Linux
- Docker
- PowerShell and Bash
- GitHub Actions CI

## Engineering constraints
- No Python backend.
- Prefer typed interfaces and explicit error states.
- Use synthetic fixtures for tests.
- No secrets, wallet keys, personal data or backup contents in Git.
- Keep provider-specific code isolated behind adapters.
- No production activation until legal, provider, security, CI and reliability gates pass.

## Current dependency state
The existing Cargo manifest has no third-party dependencies. The current offline core uses Rust standard library only. Tokio, Axum, Reqwest, Serde, SQLx, Tracing and Lettre are architectural selections, not yet integrated dependencies.
