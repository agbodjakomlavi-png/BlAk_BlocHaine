CREATE TABLE IF NOT EXISTS agreements (
    id UUID PRIMARY KEY,
    title TEXT NOT NULL,
    description TEXT NOT NULL,
    status TEXT NOT NULL,
    version INT NOT NULL CHECK (version >= 1),
    reference_currency CHAR(3) NOT NULL REFERENCES currencies(alphabetic_code),
    amount_minor BIGINT NOT NULL CHECK (amount_minor >= 0),
    amount_scale SMALLINT NOT NULL,
    settlement_mint TEXT REFERENCES settlement_assets(mint),
    content_hash TEXT,
    model_version INT NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_agreements_status ON agreements (status);
CREATE INDEX IF NOT EXISTS idx_agreements_updated_at ON agreements (updated_at);
