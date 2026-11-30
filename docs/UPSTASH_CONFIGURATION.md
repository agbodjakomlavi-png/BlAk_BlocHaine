# Upstash Configuration

## Existing Redis (do not recreate)

- Host: `sincere-turtle-41507.upstash.io`
- Protocol for Rust: `rediss://` (TLS)
- Role: temporary cache / sessions / rate-limit / locks only

## What to do in the console

See `docs/AGENT_SETUP.md` section “Upstash Console”.

## Application usage

- `infrastructure::RedisManager`
- Diagnostic key only: `agreement-platform:setup-check` (short TTL)
- Never `FLUSHDB` / `FLUSHALL`
- Rate-limit fallback: **FAIL_CLOSED**

## Free tier

See `docs/FREE_TIER_LIMITS.md`. No automatic upgrades.
