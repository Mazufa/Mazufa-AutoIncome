CREATE TABLE revenue_ledger (
 reference TEXT PRIMARY KEY CHECK (length(trim(reference)) > 0),
 recorded_at TIMESTAMPTZ NOT NULL DEFAULT now(),
 revenue_cents BIGINT NOT NULL CHECK (revenue_cents >= 0),
 cost_cents BIGINT NOT NULL CHECK (cost_cents >= 0)
);
