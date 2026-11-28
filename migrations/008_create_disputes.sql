CREATE TABLE IF NOT EXISTS disputes (
    id UUID PRIMARY KEY,
    agreement_id UUID NOT NULL REFERENCES agreements(id),
    raised_by UUID NOT NULL REFERENCES users(id),
    reason TEXT NOT NULL,
    status TEXT NOT NULL,
    decision_json JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_disputes_agreement ON disputes (agreement_id);
