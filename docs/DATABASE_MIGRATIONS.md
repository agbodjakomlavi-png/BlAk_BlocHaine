# Database Migrations

## Strategy: Expand / Migrate / Contract

1. **EXPAND** — add tables/columns compatible with the current app.
2. **MIGRATE** — dual-read/dual-write or backfill with checks.
3. **CONTRACT** — remove obsolete structures only after validation.

## Connections

- App traffic: pooled `DATABASE_URL`
- Migrations (when required): `DATABASE_URL_DIRECT` from Neon Console (non-pooler)
- Always verify `current_database() == Sollana` before applying

## Rules

- No automatic destructive migrations in production
- SQL rollback is not always possible — prefer corrective forward migrations
- Do not migrate when Neon identity is unverified
- Existing SQL files live in `migrations/` (001–013 foundations)

## Manager

`DatabaseManager` verifies identity and connectivity. A dedicated migration runner wiring to `sqlx migrate` is the next implementation step after `DATABASE_URL_DIRECT` is set locally.
