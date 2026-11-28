# Monitoring

## Endpoints

| Path | Purpose |
|------|---------|
| `GET /health` | Liveness summary |
| `GET /health/live` | Process alive |
| `GET /health/ready` | Neon ready |
| `GET /health/dependencies` | Neon, Redis, Supabase, storage, backups, update manager |
| `GET /version` | App version / env |
| `GET /metrics` | High-level gauges (no secrets) |

Statuses: `CONNECTED`, `DISCONNECTED`, `DISABLED`, `DEGRADED`, `CONFIGURATION_REQUIRED`, `QUOTA_WARNING`, `ERROR`.
