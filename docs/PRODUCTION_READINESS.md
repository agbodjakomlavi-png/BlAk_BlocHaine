# Production Readiness

## Ready now (foundations)

- Rust workspace compiles
- Neon pooled connectivity tested
- Upstash Redis TLS connectivity tested
- Health/dependency endpoints
- Supabase kept disabled safely
- Free-tier Redis confirmed (`auto_upgrade=false`)

## Not ready

- Neon Object Storage app wiring (existing private bucket `solanna` discovered; `agreement-documents` not created without authorization)
- `DATABASE_URL_DIRECT` for migrations
- Verified backup pipeline
- Paid-safe production hosting choice
- Mainnet (forbidden in this phase)

## Before any production cutover

1. Rotate all credentials previously pasted in chat
2. Manual production approval workflow
3. Verified restorable backup
4. Expand-only migrations applied to Sollana after identity check
5. Devnet escrow security review complete
