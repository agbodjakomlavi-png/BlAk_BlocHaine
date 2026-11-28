# Supabase Configuration

## Existing project

- Ref: `wnzlnipfpdqrqlqnlsco`
- URL: `https://wnzlnipfpdqrqlqnlsco.supabase.co`
- Publishable key: load from local env only (never log)

## Current policy

- `SUPABASE_ENABLED=false`
- PostgreSQL URL with `[YOUR-DATABASE-PASSWORD]` is **invalid** — leave `SUPABASE_DATABASE_URL` empty
- No dual-write with Neon
- No financial / escrow writes through Supabase

## Future (after password + RLS review)

- Auth
- Secondary read paths
- Auxiliary non-financial services
