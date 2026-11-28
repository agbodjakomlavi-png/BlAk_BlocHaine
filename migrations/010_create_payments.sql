CREATE TABLE IF NOT EXISTS payments (
    id UUID PRIMARY KEY,
    agreement_id UUID REFERENCES agreements(id),
    amount_minor BIGINT NOT NULL CHECK (amount_minor >= 0),
    currency CHAR(3) NOT NULL,
    status TEXT NOT NULL,
    method_category TEXT NOT NULL,
    provider_code TEXT NOT NULL,
    external_ref TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_payments_agreement ON payments (agreement_id);
CREATE INDEX IF NOT EXISTS idx_payments_created ON payments (created_at);
