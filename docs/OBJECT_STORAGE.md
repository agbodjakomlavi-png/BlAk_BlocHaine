# Neon Object Storage

## Status

`NEON_STORAGE_ENABLED=false` in app config until credentials are loaded into local `.env` and wiring is authorized.

## Existing remote resource (do not delete)

MCP inspection found a private bucket already present on the Neon branch:

- Name: `solanna`
- Access: `private`
- Created: 2026-11-28

## Proposed alternative name

- `agreement-documents` (private)

**Not created.** Creating/renaming requires explicit user authorization after free-tier confirmation. Existing bucket `solanna` must not be erased.

## Application rules

- Metadata + SHA-256 in Postgres; blobs in object storage
- Frontend never receives storage credentials
- Helper: `infrastructure::sha256_hex`
- Unprovisioned/unwired state reports `CONFIGURATION_REQUIRED`
