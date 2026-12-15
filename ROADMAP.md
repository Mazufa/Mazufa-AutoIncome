# Roadmap

Updated: 2026-12-16

## Milestone 0 — repository and offline core
- [x] Repository with main and develop branches.
- [x] Rust offline demo and six module identifiers.
- [x] Initial profitability calculation.
- [x] Cross-platform CI workflow definition.
- [x] Safe configuration and dry-run-only enforcement (feature branch).
- [x] In-memory resource arbiter model (feature branch).
- [x] Thermal guard model with hysteresis (feature branch).
- [x] Expanded unit tests to 20 cases (feature branch; execution not yet verified).
- [x] Task register and changelog.

## Milestone 1 — feasibility
- [ ] Verify Starlink CGNAT and IPv6 compatibility for each candidate.
- [ ] Verify provider terms, commercial use, Finland availability and payout requirements.
- [ ] Inventory actual device power, thermals and dedicated storage.
- [ ] Build full cost model including electricity, transfer, fees, wear and taxes.
- [ ] Assess benefits, pension and debt-adjustment implications before any revenue activity.

## Milestone 2 — controller services
- [ ] Define provider adapter trait and health-state model.
- [ ] Implement Tokio scheduler, cancellation and bounded retries.
- [ ] Implement process supervision and recovery.
- [ ] Add hardware telemetry integrations and real thermal limits.
- [ ] Persist events and accounting with SQLx/PostgreSQL.

## Milestone 3 — interfaces and operations
- [ ] Authenticated Axum API.
- [ ] React/TypeScript/Tailwind dashboard.
- [ ] Daily email reporting and exception alerts.
- [ ] Deployment and secret-management configuration.
- [ ] Security and cross-platform integration tests.

## Milestone 4 — validation
- [ ] Seven-day reliability test.
- [ ] Thirty-day measured profitability test.
- [ ] Provider payout verification.
- [ ] Explicit approval for each production module.

No module is production-ready. No provider has been approved for production. No purchase, payment or live workload is initiated automatically.
