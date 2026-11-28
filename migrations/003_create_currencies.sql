CREATE TABLE IF NOT EXISTS currencies (
    alphabetic_code CHAR(3) PRIMARY KEY,
    numeric_code CHAR(3) NOT NULL UNIQUE,
    official_name TEXT NOT NULL,
    minor_units SMALLINT NOT NULL CHECK (minor_units >= 0 AND minor_units <= 18),
    status TEXT NOT NULL CHECK (status IN ('active', 'historical')),
    rounding_mode TEXT NOT NULL DEFAULT 'half_even',
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
