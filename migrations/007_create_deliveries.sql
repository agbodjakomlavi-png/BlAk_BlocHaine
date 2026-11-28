CREATE TABLE IF NOT EXISTS deliveries (
    id UUID PRIMARY KEY,
    agreement_id UUID NOT NULL REFERENCES agreements(id),
    agreement_version INT NOT NULL,
    evidence_hash TEXT NOT NULL,
    notes TEXT,
    delivered_by UUID NOT NULL REFERENCES users(id),
    delivered_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    approved_at TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS idx_deliveries_agreement ON deliveries (agreement_id);
