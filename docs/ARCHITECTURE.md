# Architecture

## Principles

- Modular engines with clear boundaries
- Backend (Axum) orchestrates; Anchor program is authority over escrowed tokens
- PostgreSQL is an application database, **not** the source of truth for on-chain funds
- x402 API micropayments ≠ escrow service payments

## Crates

| Crate | Role |
|-------|------|
| `domain` | Shared models (Money as integer minor units) |
| `application` | Agreement Engine use-cases |
| `integrity_engine` | JCS + SHA-256 |
| `currency_engine` | ISO 4217 catalog |
| `fx_engine` | FxProvider trait (no invented rates) |
| `ai_engine` | AiProvider trait (fr/en/es) |
| `payment_engine` | On/off-ramp interfaces |
| `x402_adapter` | X402Provider + PayAI candidate |
| `chain_client` | Devnet RPC interface types |
| `wallet_adapter` | Wallet trait (no private keys) |
| `infrastructure` | SQLx / Postgres |

## Apps

- `apps/api` — Axum HTTP API
- `apps/web` — Dioxus WASM UI

## Chain

- `chain/programs/agreement_escrow` — Anchor program (separate workspace)
