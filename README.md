# Mazufa AutoIncome 3.0
Rust-powered autonomous revenue engine. Goal: unattended routine operation, no daily customer acquisition, minimal cost, lawful use, Starlink compatibility. No guaranteed earnings.

## Six modules
1. GPU cryptocurrency mining: existing MazufaMine RX580 rig; SWARM integration candidate.
2. CPU mining: RandomX candidate.
3. AI GPU compute: Salad candidate.
4. Distributed compute: Golem candidate.
5. Bandwidth sharing: Honeygain, EarnApp, PacketStream, Repocket candidates; high trust and IP reputation risk, disabled pending review.
6. Storage sharing: Storj, Sia, Filecoin, Arweave candidates; dedicated empty storage only, never backup archives.

## Hardware
Existing 6x RX580 rig, reported 858 W; Ryzen 5900X, RTX3060 12GB, 128GB RAM; future HP dual Xeon server subject to repair. Starlink Residential Max; CGNAT and IPv6 compatibility must be tested. No new purchases before measured viability.

## Stack
Rust, Tokio, Axum, Reqwest, Serde, SQLx/PostgreSQL, Tracing, Lettre; React/TypeScript/Tailwind dashboard; Docker, PowerShell/Bash, GitHub Actions. No Python backend. Initial core may use standard library to minimize dependencies.

## Architecture
Provider adapters -> verified telemetry -> profitability engine -> resource arbitration -> supervised execution -> ledger and reporting. Full marginal electricity cost, fees, wear and stale-data rejection. Storage availability and existing workloads must not be interrupted by price switching. Default dry run; no live activation until approved. No arbitrary remote commands, no proxy traffic on personal network, no secrets in Git. Separate workloads from personal files and backups.

## Roadmap
- [ ] Verify provider terms, Finland eligibility, payouts, Starlink compatibility and costs.
- [ ] Inventory hardware and dedicated storage.
- [ ] Implement six adapters with documented APIs.
- [ ] Implement scheduler, resource locks, process supervision, recovery and thermal limits.
- [ ] Implement electricity and revenue feeds, accounting and profitability.
- [ ] Implement authenticated API, database, dashboard, daily email.
- [ ] Test Windows/Linux, security, CI, seven-day reliability and 30-day profitability.
- [ ] Verify taxes, benefits and debt adjustment obligations.
- [ ] Approve production only after successful tests.

No automatic payout or provider support is confirmed. No new spending or live service activation by default.


## Current implementation status (2026-12-16)
The default branch remains an offline demo. The feature branch `feature/controller-core-hardening` adds validated dry-run configuration, a profitability decision policy, an in-memory resource reservation model, a thermal guard with hysteresis, and 20 unit-test cases. These changes have not yet passed a verified CI run and are not production-ready.

## Project references
- [Architecture](ARCHITECTURE.md)
- [Technology stack](TECH_STACK.md)
- [Roadmap](ROADMAP.md)
- [Tracked tasks](TASKS.md)
- [Changelog](CHANGELOG.md)
- [Security](SECURITY.md)
- [Development instructions](AGENTS.md)

Tokio, Axum, Reqwest, Serde, SQLx, Tracing and Lettre are selected technologies but are not yet integrated dependencies. No provider adapter, scheduler, process supervisor, database, REST API, dashboard, or live workload is implemented.


CI verification: a fresh push is used to check whether the previous billing-related startup failure has cleared. Test results remain unverified until the workflow completes.
