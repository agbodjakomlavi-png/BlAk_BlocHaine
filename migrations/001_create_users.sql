CREATE TABLE IF NOT EXISTS users (
    id UUID PRIMARY KEY,
    display_name TEXT NOT NULL,
    email TEXT UNIQUE,
    preferred_language TEXT NOT NULL CHECK (preferred_language IN ('fr', 'en', 'es')),
    preferred_currency CHAR(3) NOT NULL,
    model_version INT NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_users_created_at ON users (created_at);
