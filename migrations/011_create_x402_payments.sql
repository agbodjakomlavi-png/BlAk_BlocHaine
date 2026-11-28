CREATE TABLE IF NOT EXISTS x402_payments (
    id UUID PRIMARY KEY,
    resource TEXT NOT NULL,
    network TEXT NOT NULL,
    scheme TEXT NOT NULL,
    amount TEXT NOT NULL,
    asset TEXT NOT NULL,
    idempotency_key TEXT NOT NULL UNIQUE,
    settlement_state TEXT NOT NULL,
    tx_hash TEXT,
    receipt_json JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
-- Distinct from escrow payments (agreements/payments).
CREATE INDEX IF NOT EXISTS idx_x402_created ON x402_payments (created_at);
