# Neon Configuration

## Existing project (do not recreate)

- Endpoint hint: `ep-solitary-flower-be8s5gwg`
- Region: AWS `us-east-2`
- Database name: `Sollana`
- App connection: **pooled** URL in `DATABASE_URL`
- Migrations: set `DATABASE_URL_DIRECT` from Neon Console (non-pooler) when needed

## Application usage

- SQLx pool via `infrastructure::DatabaseManager`
- Identity check: `SELECT current_database()` must match `NEON_DATABASE_NAME`
- Health: `/health/dependencies` → `neon_postgres`

## Object Storage

- Proposed private bucket: `agreement-documents`
- Keep `NEON_STORAGE_ENABLED=false` until free-tier confirmation + explicit authorization for `neon config` / `neon deploy`

## Agent tools

See `docs/AGENT_SETUP.md`. MCP/CLI manage the account; they do not replace Rust `DATABASE_URL`.
