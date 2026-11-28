CREATE TABLE IF NOT EXISTS agreement_versions (
    id UUID PRIMARY KEY,
    agreement_id UUID NOT NULL REFERENCES agreements(id),
    version INT NOT NULL,
    terms_json JSONB NOT NULL,
    content_hash TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (agreement_id, version)
);
CREATE INDEX IF NOT EXISTS idx_agreement_versions_agreement ON agreement_versions (agreement_id);
