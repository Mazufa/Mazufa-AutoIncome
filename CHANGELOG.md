# Changelog

## 2026-12-16 — controller core hardening (feature/controller-core-hardening)
- Expanded offline profitability core with explicit decision states and configurable minimum margin.
- Added safe runtime configuration validation; live mode is rejected because workload execution is not implemented.
- Added an in-memory resource reservation model with capacity and duplicate-acquisition checks.
- Added a thermal guard with hysteresis and fail-safe behavior for invalid sensor values.
- Expanded synthetic unit coverage from 5 to 20 tests.
- No provider integration, process execution, database, API, or live workload was added.
- Test execution: pending GitHub Actions verification; no local test result is claimed.
