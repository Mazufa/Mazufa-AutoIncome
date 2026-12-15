CREATE TABLE observations (
 id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
 observed_at TIMESTAMPTZ NOT NULL DEFAULT now(),
 module TEXT NOT NULL CHECK (module IN ('GpuMining','CpuMining','AiCompute','DistributedCompute','Bandwidth','Storage')),
 decision TEXT NOT NULL CHECK (decision IN ('Unavailable','ObserveOnly','Unprofitable','BelowMargin','Candidate')),
 simulated BOOLEAN NOT NULL DEFAULT TRUE CHECK (simulated)
);
CREATE INDEX observations_module_time ON observations(module, observed_at DESC);
