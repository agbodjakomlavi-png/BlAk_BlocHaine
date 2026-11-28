CREATE TABLE IF NOT EXISTS blockchain_transactions (
    id UUID PRIMARY KEY,
    signature TEXT NOT NULL UNIQUE,
    agreement_id UUID REFERENCES agreements(id),
    instruction TEXT NOT NULL,
    status TEXT NOT NULL,
    slot BIGINT,
    raw_json JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_chain_tx_agreement ON blockchain_transactions (agreement_id);
CREATE INDEX IF NOT EXISTS idx_chain_tx_created ON blockchain_transactions (created_at);
