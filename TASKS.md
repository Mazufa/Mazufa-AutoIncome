# Development task register

Updated: 2026-12-16

Status: Done means implementation evidence exists; In progress means partial; Pending means not implemented or external verification required.

## Foundation
- [x] Private GitHub repository and main/develop branches.
- [x] Rust crate and offline demonstration.
- [x] Six module identifiers and initial profitability calculation.
- [x] GitHub Actions workflow definition (prior Windows/Linux CI passed).
- [x] Safe-by-default development rules and security baseline.
- [x] Configuration validation, dry-run-only enforcement, in-memory resource reservation, thermal hysteresis, expanded unit tests (prior core CI passed).

## Phase 1 — feasibility and compliance
- [ ] Verify Starlink CGNAT / IPv6 compatibility per provider.
- [ ] Review provider terms and commercial-use permissions.
- [ ] Verify Finland availability, minimum payouts, KYC and payout rails.
- [ ] Inventory hardware, power draw, thermals and dedicated storage.
- [ ] Model full electricity cost, fees, wear and taxes.
- [ ] Review impacts on pension, benefits and debt adjustment with authoritative sources.

## Phase 2 — six service modules
- [ ] GPU mining adapter (MazufaMine / SWARM candidate).
- [ ] CPU mining adapter.
- [ ] AI compute adapter.
- [ ] Distributed compute adapter.
- [ ] Bandwidth adapter (disabled pending abuse/IP/network review).
- [ ] Storage adapter (dedicated empty storage only; backups excluded).

## Phase 3 — controller
- [x] Offline profitability foundation.
- [x] Synthetic telemetry age and validity checks.
- [x] Dry-run-only configuration guard.
- [x] In-memory resource arbitration model.
- [x] Thermal guard model with hysteresis.
- [x] Tokio scheduler and cancellation; wired into dry-run main, new CI pending.
- [ ] Provider adapter interface and health states.
- [ ] Process supervision, bounded retries and recovery.
- [ ] Persistent event and revenue ledger (SQLx/PostgreSQL).
- [ ] Structured operational logging added; metrics pending.

## Phase 4 — interfaces and operations
- [ ] Loopback read-only Axum diagnostics added; authenticated API pending.
- [ ] Static React / TypeScript preview added; telemetry integration pending.
- [ ] Daily email report and exception notifications.
- [ ] Deployment manifests and secret management.
- [ ] Windows and Linux integration tests.
- [ ] Security review and threat model.
- [ ] Seven-day reliability test.
- [ ] Thirty-day profitability test.

## Release gates
No live workloads, provider account changes, purchases, payments, or automatic fund transfers without explicit approval. No production-ready claim until CI, integration, security, and reliability gates have passed.
