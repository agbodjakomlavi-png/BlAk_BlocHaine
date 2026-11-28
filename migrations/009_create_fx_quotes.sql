CREATE TABLE IF NOT EXISTS fx_quotes (
    id UUID PRIMARY KEY,
    from_currency CHAR(3) NOT NULL REFERENCES currencies(alphabetic_code),
    to_asset_mint TEXT NOT NULL,
    rate NUMERIC NOT NULL CHECK (rate > 0),
    fee_minor BIGINT NOT NULL CHECK (fee_minor >= 0),
    source TEXT NOT NULL,
    collected_at TIMESTAMPTZ NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL,
    final_amount_minor BIGINT NOT NULL,
    input_amount_minor BIGINT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_fx_quotes_expires ON fx_quotes (expires_at);
