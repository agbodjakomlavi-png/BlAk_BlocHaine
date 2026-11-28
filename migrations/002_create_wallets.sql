CREATE TABLE IF NOT EXISTS wallets (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id),
    public_key TEXT NOT NULL,
    label TEXT,
    network TEXT NOT NULL CHECK (network IN ('solana-devnet', 'devnet')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (network, public_key)
);
CREATE INDEX IF NOT EXISTS idx_wallets_user_id ON wallets (user_id);
-- NOTE: private keys must never be stored in this table.
