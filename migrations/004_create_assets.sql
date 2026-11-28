CREATE TABLE IF NOT EXISTS settlement_assets (
    mint TEXT PRIMARY KEY,
    symbol TEXT NOT NULL,
    decimals SMALLINT NOT NULL,
    network TEXT NOT NULL CHECK (network IN ('solana-devnet', 'devnet')),
    reference_currency CHAR(3) NOT NULL REFERENCES currencies(alphabetic_code),
    active BOOLEAN NOT NULL DEFAULT TRUE,
    source TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_assets_symbol ON settlement_assets (symbol);
