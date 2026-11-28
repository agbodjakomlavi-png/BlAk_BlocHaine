# Development

## Prerequisites

- Rust stable (see `rust-toolchain.toml`)
- Docker (PostgreSQL)
- Optional: Solana CLI, Anchor 0.32.1, dioxus-cli

## Commands

```bash
docker compose up -d
cp .env.example .env
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets
cargo run -p agreement_api
```

### Anchor (when installed)

```bash
cd chain
anchor build
```

### Migrations

Apply SQL files in `migrations/` with your preferred tool (`sqlx migrate`, `psql`, etc.).
Foundation phase ships raw SQL migrations.

## Coding rules

- No `f32`/`f64` for monetary amounts
- No Mainnet configuration
- No secrets in frontend or git
- Mark provisional API responses with `"provisional": true`
