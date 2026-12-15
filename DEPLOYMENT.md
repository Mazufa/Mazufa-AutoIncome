# AutoIncome development deployment
AutoIncome is separate from Mazufa IT Solutions. No remote support component belongs here.
Run cargo run locally; the dry-run controller binds only 127.0.0.1:8080. GET /health and /status are local read-only diagnostics, not a public authenticated API. Optional DATABASE_URL enables PostgreSQL migrations and simulated observation persistence. Do not expose the port publicly. No provider telemetry or live execution is configured.
Dashboard preview: Cloudflare Pages root dashboard, build npm run build, output dist, Node 22. Static preview only; no secrets in VITE variables. Production requires authenticated API, verified providers, database integration tests, security review and reliability tests.
