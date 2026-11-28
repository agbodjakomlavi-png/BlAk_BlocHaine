# API

Base: `http://localhost:8080`

| Method | Path | Notes |
|--------|------|-------|
| GET | `/health` | Liveness |
| GET | `/ready` | DB readiness |
| POST | `/api/v1/agreements` | Creates in-memory draft (provisional) |
| GET | `/api/v1/agreements/:id` | Persistence pending |
| POST | `/api/v1/agreements/:id/accept` | Scaffold |
| POST | `/api/v1/agreements/:id/verify` | Scaffold |
| POST | `/api/v1/agreements/:id/deliver` | Scaffold |
| GET | `/api/v1/currencies` | Bootstrap ISO subset |
| GET | `/api/v1/assets` | USDC/EURC Devnet mints |
| POST | `/api/v1/fx/quote` | Refuses invented rates |
| POST | `/api/v1/ai/structure` | Mock AI provider |
| GET | `/api/v1/transactions` | Empty until indexer |
| GET | `/api/v1/x402/demo` | Micropayment info (not escrow) |

CORS: restrictive (`http://localhost:8080`).
