# Architecture

## Runtime data flow
Provider adapters -> validated telemetry -> profitability engine -> resource arbiter -> supervised workload -> revenue ledger -> reporting.

## Current implementation
The crate currently provides:
- Six stable module identifiers.
- Net hourly profitability calculation from revenue, declared fees, measured power and electricity price.
- Rejection of stale, negative and non-finite inputs.
- Explicit decisions: unavailable, observation-only, unprofitable, below-margin and candidate.
- Safe runtime configuration validation; live execution is rejected.
- In-memory resource reservations with capacity and duplicate-acquisition checks.
- Thermal guard model with pause/resume hysteresis and fail-safe invalid-sensor behavior.
- Offline demonstration only.

## Planned components
- config: validated configuration and safe defaults.
- controller: top-level orchestration and state transitions.
- scheduler: Tokio tasks, cancellation and cadence.
- profitability: revenue/cost model and minimum margin.
- electricity: tariff and metering inputs.
- hardware: device discovery and telemetry.
- modules: six isolated provider adapters.
- security: credentials, isolation, authentication and audit.
- reporting: ledger, summaries and alerts.
- database: SQLx/PostgreSQL persistence.
- api: authenticated Axum REST interface.
- dashboard: React/TypeScript/Tailwind.
- tests, deployment and docs.

## Safety invariants
- Dry-run is the only supported runtime mode.
- Invalid or stale telemetry cannot authorize a workload.
- Bandwidth and storage are observation-only in the current decision engine.
- No arbitrary remote command execution or automatic money transfers.
- Personal files and backups are outside storage-sharing workloads.
- Storage service availability must not be interrupted by electricity-price switching.
- Provider adapters remain inactive until provider terms, eligibility and network risks are verified.

## Not implemented
No provider API integration, process supervisor, persistent database, scheduler, REST API, dashboard, email delivery or live execution exists yet.
