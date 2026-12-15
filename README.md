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


## Current implementation status
Core unit tests and Clippy passed on Windows and Linux in run 49675720029 before the runtime changes. The feature branch now includes a Tokio dry-run runtime, loopback-only Axum diagnostics, optional PostgreSQL observation persistence, structured logging and a static React preview. New CI results are pending. No live provider adapters, authenticated public API, actual revenue ledger, SMTP delivery or workload execution are implemented.
See TASKS.md and DEPLOYMENT.md.
